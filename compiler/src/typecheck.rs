use std::collections::HashMap;

use crate::ast::*;
use crate::token::Span;

#[derive(Debug, Clone)]
pub struct FnSig {
    pub params: Vec<Type>,
    pub ret: Type,
}

#[derive(Debug, Clone)]
struct VarInfo {
    ty: Type,
    mutable: bool,
}

pub struct TypeChecker {
    pub structs: HashMap<String, Vec<(String, Type)>>,
    pub const_ints: HashMap<String, i64>,
    pub functions: HashMap<String, FnSig>,
    scopes: Vec<HashMap<String, VarInfo>>,
    current_ret: Type,
    loop_depth: usize,
}

impl TypeChecker {
    pub fn new() -> Self {
        Self {
            structs: HashMap::new(),
            const_ints: HashMap::new(),
            functions: HashMap::new(),
            scopes: vec![HashMap::new()],
            current_ret: Type::Void,
            loop_depth: 0,
        }
    }

    fn err<T>(span: &Span, msg: &str) -> Result<T, String> {
        Err(format!("{}:{}:{}: {}", span.file, span.line, span.col, msg))
    }

    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    fn insert_var(&mut self, name: String, ty: Type, mutable: bool) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name, VarInfo { ty, mutable });
        }
    }

    fn lookup_var(&self, name: &str) -> Option<&VarInfo> {
        for scope in self.scopes.iter().rev() {
            if let Some(info) = scope.get(name) {
                return Some(info);
            }
        }
        None
    }

    fn eval_const_int(&self, expr: &Expr) -> Option<i64> {
        match &expr.kind {
            ExprKind::Int(v) => Some(*v),
            ExprKind::Ident(n) => self.const_ints.get(n).copied(),
            ExprKind::Unary { op: UnOp::Neg, expr } => self.eval_const_int(expr).map(|v| -v),
            ExprKind::Binary { op, left, right } => {
                let l = self.eval_const_int(left)?;
                let r = self.eval_const_int(right)?;
                match op {
                    BinOp::Add => Some(l + r),
                    BinOp::Sub => Some(l - r),
                    BinOp::Mul => Some(l * r),
                    BinOp::Div if r != 0 => Some(l / r),
                    BinOp::Mod if r != 0 => Some(l % r),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn resolve_array_len(&self, len: &ArrayLen, span: &Span) -> Result<usize, String> {
        match len {
            ArrayLen::Lit(n) => Ok(*n),
            ArrayLen::Const(name) => match self.const_ints.get(name) {
                Some(&v) if v >= 0 => Ok(v as usize),
                Some(_) => Self::err(span, &format!("Array length constant '{}' cannot be negative", name)),
                None => Self::err(span, &format!("Unknown array length constant '{}'", name)),
            },
        }
    }

    fn resolve_type(&self, te: &TypeExpr, span: &Span) -> Result<Type, String> {
        match te {
            TypeExpr::Named(name) => match name.as_str() {
                "i32" => Ok(Type::I32),
                "i64" => Ok(Type::I64),
                "u8" => Ok(Type::U8),
                "f32" => Ok(Type::F32),
                "f64" => Ok(Type::F64),
                "bool" => Ok(Type::Bool),
                "str" => Ok(Type::Str),
                "void" => Ok(Type::Void),
                other => {
                    if self.structs.contains_key(other) {
                        Ok(Type::Struct(other.to_string()))
                    } else {
                        Self::err(span, &format!("Unknown type '{}'", other))
                    }
                }
            },
            TypeExpr::Array(elem, len) => {
                let ety = self.resolve_type(elem, span)?;
                let n = self.resolve_array_len(len, span)?;
                Ok(Type::Array(Box::new(ety), n))
            }
            TypeExpr::Ref(inner, is_mut) => {
                let ity = self.resolve_type(inner, span)?;
                Ok(Type::Ref(Box::new(ity), *is_mut))
            }
        }
    }

    fn is_int(ty: &Type) -> bool {
        matches!(ty, Type::I32 | Type::I64 | Type::U8)
    }

    fn is_float(ty: &Type) -> bool {
        matches!(ty, Type::F32 | Type::F64)
    }

    fn is_numeric(ty: &Type) -> bool {
        Self::is_int(ty) || Self::is_float(ty)
    }

    fn can_coerce_literal(expr: &Expr, expected: &Type) -> bool {
        match &expr.kind {
            ExprKind::Int(_) => Self::is_int(expected),
            ExprKind::Float(_) => Self::is_float(expected),
            ExprKind::Unary { op: UnOp::Neg, expr: inner } => Self::can_coerce_literal(inner, expected),
            _ => false,
        }
    }

    fn types_compatible(expected: &Type, actual: &Type, expr: &Expr) -> bool {
        if expected == actual {
            return true;
        }
        if Self::can_coerce_literal(expr, expected) {
            return true;
        }
        // Allow &mut T to coerce to &T
        if let (Type::Ref(e_inner, false), Type::Ref(a_inner, true)) = (expected, actual) {
            return e_inner == a_inner;
        }
        false
    }

    fn set_literal_type(expr: &mut Expr, ty: &Type) {
        match &mut expr.kind {
            ExprKind::Int(_) if Self::is_int(ty) => expr.ty = Some(ty.clone()),
            ExprKind::Float(_) if Self::is_float(ty) => expr.ty = Some(ty.clone()),
            ExprKind::Unary { op: UnOp::Neg, expr: inner } => {
                Self::set_literal_type(inner, ty);
                expr.ty = inner.ty.clone();
            }
            _ => {}
        }
    }

    pub fn check_program(&mut self, prog: &mut Program) -> Result<(), String> {
        // Pass 1: register struct names
        for item in &prog.items {
            if let Item::Struct(s) = item {
                if self.structs.contains_key(&s.name) {
                    return Self::err(&s.span, &format!("Duplicate struct '{}'", s.name));
                }
                self.structs.insert(s.name.clone(), Vec::new());
            }
        }

        // Pass 2: consts (so array sizes can use them)
        for item in &mut prog.items {
            if let Item::Const(c) = item {
                let ty = self.check_expr(&mut c.value, c.ty.as_ref().map(|t| self.resolve_type(t, &c.span)).transpose()?.as_ref())?;
                if let Some(te) = &c.ty {
                    let expected = self.resolve_type(te, &c.span)?;
                    if !Self::types_compatible(&expected, &ty, &c.value) {
                        return Self::err(&c.span, &format!("Constant '{}' type mismatch: expected {:?}, got {:?}", c.name, expected, ty));
                    }
                    Self::set_literal_type(&mut c.value, &expected);
                    if let Some(v) = self.eval_const_int(&c.value) {
                        self.const_ints.insert(c.name.clone(), v);
                    }
                    self.insert_var(c.name.clone(), expected, false);
                } else {
                    if let Some(v) = self.eval_const_int(&c.value) {
                        self.const_ints.insert(c.name.clone(), v);
                    }
                    self.insert_var(c.name.clone(), ty, false);
                }
            }
        }

        // Pass 3: struct fields
        let mut resolved_structs = Vec::new();
        for item in &prog.items {
            if let Item::Struct(s) = item {
                let mut fields = Vec::new();
                for f in &s.fields {
                    let fty = self.resolve_type(&f.ty, &f.span)?;
                    fields.push((f.name.clone(), fty));
                }
                resolved_structs.push((s.name.clone(), fields));
            }
        }
        for (name, fields) in resolved_structs {
            self.structs.insert(name, fields);
        }

        // Pass 4: function signatures
        for item in &prog.items {
            match item {
                Item::ExternFn(f) => {
                    let mut params = Vec::new();
                    for p in &f.params {
                        params.push(self.resolve_type(&p.ty, &p.span)?);
                    }
                    let ret = match &f.ret_ty {
                        Some(t) => self.resolve_type(t, &f.span)?,
                        None => Type::Void,
                    };
                    self.functions.insert(f.name.clone(), FnSig { params, ret });
                }
                Item::Fn(f) => {
                    if self.functions.contains_key(&f.name) {
                        return Self::err(&f.span, &format!("Duplicate function '{}'", f.name));
                    }
                    let mut params = Vec::new();
                    for p in &f.params {
                        params.push(self.resolve_type(&p.ty, &p.span)?);
                    }
                    let ret = match &f.ret_ty {
                        Some(t) => self.resolve_type(t, &f.span)?,
                        None => Type::Void,
                    };
                    self.functions.insert(f.name.clone(), FnSig { params, ret });
                }
                _ => {}
            }
        }

        if !self.functions.contains_key("main") {
            return Err("Program has no 'main' function".to_string());
        }

        // Pass 5: function bodies
        for item in &mut prog.items {
            if let Item::Fn(f) = item {
                let sig = self.functions.get(&f.name).unwrap().clone();
                self.current_ret = sig.ret;
                self.push_scope();
                for (p, pty) in f.params.iter().zip(sig.params.iter()) {
                    // References or value params are bindable; value params can be reassigned if needed? Let's keep params immutable unless &mut
                    self.insert_var(p.name.clone(), pty.clone(), false);
                }
                for stmt in &mut f.body {
                    self.check_stmt(stmt)?;
                }
                self.pop_scope();
            }
        }

        Ok(())
    }

    fn check_stmt(&mut self, stmt: &mut Stmt) -> Result<(), String> {
        match stmt {
            Stmt::Let {
                name,
                mutable,
                ty,
                value,
                span,
            } => {
                let expected = ty
                    .as_ref()
                    .map(|te| self.resolve_type(te, span))
                    .transpose()?;
                let actual = self.check_expr(value, expected.as_ref())?;
                let final_ty = if let Some(exp) = expected {
                    if !Self::types_compatible(&exp, &actual, value) {
                        return Self::err(
                            span,
                            &format!(
                                "Type mismatch for '{}': expected {:?}, got {:?}",
                                name, exp, actual
                            ),
                        );
                    }
                    Self::set_literal_type(value, &exp);
                    exp
                } else {
                    actual
                };
                self.insert_var(name.clone(), final_ty, *mutable);
                Ok(())
            }
            Stmt::Assign {
                target,
                op,
                value,
                span,
            } => {
                let target_ty = self.check_expr(target, None)?;
                self.ensure_mutable_lvalue(target, span)?;
                let val_ty = self.check_expr(value, Some(&target_ty))?;
                if !Self::types_compatible(&target_ty, &val_ty, value) {
                    return Self::err(
                        span,
                        &format!(
                            "Assignment type mismatch: cannot assign {:?} to {:?}",
                            val_ty, target_ty
                        ),
                    );
                }
                Self::set_literal_type(value, &target_ty);
                if !matches!(op, AssignOp::Assign) && !Self::is_numeric(&target_ty) {
                    return Self::err(span, "Compound assignment requires numeric type");
                }
                Ok(())
            }
            Stmt::If {
                cond,
                then_body,
                else_body,
                span,
            } => {
                let cty = self.check_expr(cond, Some(&Type::Bool))?;
                if cty != Type::Bool {
                    return Self::err(span, &format!("'if' condition must be bool, got {:?}", cty));
                }
                self.push_scope();
                for s in then_body {
                    self.check_stmt(s)?;
                }
                self.pop_scope();
                if let Some(eb) = else_body {
                    self.push_scope();
                    for s in eb {
                        self.check_stmt(s)?;
                    }
                    self.pop_scope();
                }
                Ok(())
            }
            Stmt::While { cond, body, span } => {
                let cty = self.check_expr(cond, Some(&Type::Bool))?;
                if cty != Type::Bool {
                    return Self::err(span, &format!("'while' condition must be bool, got {:?}", cty));
                }
                self.push_scope();
                self.loop_depth += 1;
                for s in body {
                    self.check_stmt(s)?;
                }
                self.loop_depth -= 1;
                self.pop_scope();
                Ok(())
            }
            Stmt::For {
                var,
                start,
                end,
                body,
                span,
            } => {
                let mut sty = self.check_expr(start, None)?;
                let ety = self.check_expr(end, Some(&sty))?;
                if !Self::is_int(&sty) || !Self::is_int(&ety) {
                    return Self::err(span, "For loop range must be integer");
                }
                if sty != ety {
                    if Self::can_coerce_literal(start, &ety) {
                        Self::set_literal_type(start, &ety);
                        sty = ety;
                    } else if Self::can_coerce_literal(end, &sty) {
                        Self::set_literal_type(end, &sty);
                    } else {
                        return Self::err(span, "For loop range start and end types must match");
                    }
                }
                self.push_scope();
                self.insert_var(var.clone(), sty, false);
                self.loop_depth += 1;
                for s in body {
                    self.check_stmt(s)?;
                }
                self.loop_depth -= 1;
                self.pop_scope();
                Ok(())
            }
            Stmt::Return { value, span } => {
                let expected = self.current_ret.clone();
                match (value, &expected) {
                    (None, Type::Void) => Ok(()),
                    (None, other) => {
                        Self::err(span, &format!("Expected return value of type {:?}", other))
                    }
                    (Some(v), Type::Void) => {
                        let _ = self.check_expr(v, None)?;
                        Self::err(span, "Void function cannot return a value")
                    }
                    (Some(v), exp) => {
                        let actual = self.check_expr(v, Some(exp))?;
                        if !Self::types_compatible(exp, &actual, v) {
                            return Self::err(
                                span,
                                &format!("Return type mismatch: expected {:?}, got {:?}", exp, actual),
                            );
                        }
                        Self::set_literal_type(v, exp);
                        Ok(())
                    }
                }
            }
            Stmt::Break(span) => {
                if self.loop_depth == 0 {
                    Self::err(span, "'break' used outside of loop")
                } else {
                    Ok(())
                }
            }
            Stmt::Continue(span) => {
                if self.loop_depth == 0 {
                    Self::err(span, "'continue' used outside of loop")
                } else {
                    Ok(())
                }
            }
            Stmt::Expr(e) => {
                self.check_expr(e, None)?;
                Ok(())
            }
        }
    }

    fn ensure_mutable_lvalue(&self, expr: &Expr, span: &Span) -> Result<(), String> {
        match &expr.kind {
            ExprKind::Ident(name) => {
                let info = self
                    .lookup_var(name)
                    .ok_or_else(|| format!("{}:{}:{}: Unknown variable '{}'", span.file, span.line, span.col, name))?;
                if !info.mutable {
                    return Self::err(span, &format!("Cannot assign to immutable variable '{}' (use 'var' instead of 'let')", name));
                }
                Ok(())
            }
            ExprKind::Index { target, .. } => {
                if let Some(Type::Ref(_, is_mut)) = &target.ty {
                    if !is_mut {
                        return Self::err(span, "Cannot mutate through immutable reference '&[T; N]'");
                    }
                    return Ok(());
                }
                self.ensure_mutable_lvalue(target, span)
            }
            ExprKind::Field { target, .. } => {
                if let Some(Type::Ref(_, is_mut)) = &target.ty {
                    if !is_mut {
                        return Self::err(span, "Cannot mutate through immutable reference '&T'");
                    }
                    return Ok(());
                }
                self.ensure_mutable_lvalue(target, span)
            }
            _ => Self::err(span, "Invalid assignment target"),
        }
    }

    fn check_expr(&mut self, expr: &mut Expr, hint: Option<&Type>) -> Result<Type, String> {
        let span = expr.span.clone();
        let ty = match &mut expr.kind {
            ExprKind::Int(_) => match hint {
                Some(t) if Self::is_int(t) => t.clone(),
                _ => Type::I64,
            },
            ExprKind::Float(_) => match hint {
                Some(t) if Self::is_float(t) => t.clone(),
                _ => Type::F64,
            },
            ExprKind::Str(_) => Type::Str,
            ExprKind::Bool(_) => Type::Bool,
            ExprKind::Ident(name) => {
                let info = self.lookup_var(name).ok_or_else(|| {
                    format!("{}:{}:{}: Undefined variable '{}'", span.file, span.line, span.col, name)
                })?;
                info.ty.clone()
            }
            ExprKind::Unary { op, expr: inner } => {
                let ity = self.check_expr(inner, hint)?;
                match op {
                    UnOp::Neg => {
                        if !Self::is_numeric(&ity) {
                            return Self::err(&span, "Unary '-' requires numeric operand");
                        }
                        ity
                    }
                    UnOp::Not => {
                        if ity != Type::Bool {
                            return Self::err(&span, "Unary '!' requires bool operand");
                        }
                        Type::Bool
                    }
                }
            }
            ExprKind::AddrOf { is_mut, expr: inner } => {
                let ity = self.check_expr(inner, None)?;
                if *is_mut {
                    self.ensure_mutable_lvalue(inner, &span)?;
                }
                Type::Ref(Box::new(ity), *is_mut)
            }
            ExprKind::Cast { expr: inner, ty: target_te } => {
                let _ = self.check_expr(inner, None)?;
                self.resolve_type(target_te, &span)?
            }
            ExprKind::Binary { op, left, right } => {
                let lty = self.check_expr(left, hint)?;
                let rty = self.check_expr(right, Some(&lty))?;
                let common = if Self::can_coerce_literal(right, &lty) {
                    Self::set_literal_type(right, &lty);
                    lty.clone()
                } else if Self::can_coerce_literal(left, &rty) {
                    Self::set_literal_type(left, &rty);
                    rty.clone()
                } else if lty == rty {
                    lty.clone()
                } else {
                    return Self::err(
                        &span,
                        &format!("Type mismatch in binary expression: {:?} vs {:?}", lty, rty),
                    );
                };

                match op {
                    BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div => {
                        if !Self::is_numeric(&common) {
                            return Self::err(&span, "Arithmetic operator requires numeric types");
                        }
                        common
                    }
                    BinOp::Mod => {
                        if !Self::is_int(&common) {
                            return Self::err(&span, "'%' operator requires integer types");
                        }
                        common
                    }
                    BinOp::Eq | BinOp::NotEq => Type::Bool,
                    BinOp::Lt | BinOp::LtEq | BinOp::Gt | BinOp::GtEq => {
                        if !Self::is_numeric(&common) {
                            return Self::err(&span, "Comparison operator requires numeric types");
                        }
                        Type::Bool
                    }
                    BinOp::And | BinOp::Or => {
                        if common != Type::Bool {
                            return Self::err(&span, "Logical operator requires bool operands");
                        }
                        Type::Bool
                    }
                }
            }
            ExprKind::Call { callee, args } => {
                if callee == "print" {
                    if args.len() != 1 {
                        return Self::err(&span, "print() expects exactly 1 argument");
                    }
                    let aty = self.check_expr(&mut args[0], None)?;
                    match aty {
                        Type::I32 | Type::I64 | Type::U8 | Type::F32 | Type::F64 | Type::Bool | Type::Str => {}
                        _ => return Self::err(&span, &format!("Cannot print value of type {:?}", aty)),
                    }
                    Type::Void
                } else {
                    let sig = self.functions.get(callee).cloned().ok_or_else(|| {
                        format!("{}:{}:{}: Undefined function '{}'", span.file, span.line, span.col, callee)
                    })?;
                    if args.len() != sig.params.len() {
                        return Self::err(
                            &span,
                            &format!(
                                "Function '{}' expects {} arguments, got {}",
                                callee,
                                sig.params.len(),
                                args.len()
                            ),
                        );
                    }
                    for (arg, pty) in args.iter_mut().zip(sig.params.iter()) {
                        let aty = self.check_expr(arg, Some(pty))?;
                        if !Self::types_compatible(pty, &aty, arg) {
                            return Self::err(
                                &arg.span,
                                &format!(
                                    "Argument type mismatch in call to '{}': expected {:?}, got {:?}",
                                    callee, pty, aty
                                ),
                            );
                        }
                        Self::set_literal_type(arg, pty);
                    }
                    sig.ret
                }
            }
            ExprKind::Index { target, index } => {
                let tty = self.check_expr(target, None)?;
                let ity = self.check_expr(index, None)?;
                if !Self::is_int(&ity) {
                    return Self::err(&span, "Array index must be an integer");
                }
                match &tty {
                    Type::Array(elem, _) => (**elem).clone(),
                    Type::Ref(inner, _) => match inner.as_ref() {
                        Type::Array(elem, _) => (**elem).clone(),
                        _ => return Self::err(&span, &format!("Cannot index non-array type {:?}", tty)),
                    },
                    _ => return Self::err(&span, &format!("Cannot index non-array type {:?}", tty)),
                }
            }
            ExprKind::Field { target, field } => {
                let tty = self.check_expr(target, None)?;
                let struct_name = match &tty {
                    Type::Struct(n) => n.clone(),
                    Type::Ref(inner, _) => match inner.as_ref() {
                        Type::Struct(n) => n.clone(),
                        _ => return Self::err(&span, &format!("Cannot access field '{}' on {:?}", field, tty)),
                    },
                    _ => return Self::err(&span, &format!("Cannot access field '{}' on {:?}", field, tty)),
                };
                let fields = self
                    .structs
                    .get(&struct_name)
                    .ok_or_else(|| format!("Unknown struct '{}'", struct_name))?;
                fields
                    .iter()
                    .find(|(n, _)| n == field)
                    .map(|(_, t)| t.clone())
                    .ok_or_else(|| {
                        format!(
                            "{}:{}:{}: Struct '{}' has no field '{}'",
                            span.file, span.line, span.col, struct_name, field
                        )
                    })?
            }
            ExprKind::StructLit { name, fields } => {
                let def = self.structs.get(name).cloned().ok_or_else(|| {
                    format!("{}:{}:{}: Unknown struct '{}'", span.file, span.line, span.col, name)
                })?;
                if fields.len() != def.len() {
                    return Self::err(
                        &span,
                        &format!(
                            "Struct '{}' expects {} fields, got {}",
                            name,
                            def.len(),
                            fields.len()
                        ),
                    );
                }
                for (fname, fval) in fields.iter_mut() {
                    let expected = def
                        .iter()
                        .find(|(n, _)| n == fname)
                        .map(|(_, t)| t.clone())
                        .ok_or_else(|| {
                            format!(
                                "{}:{}:{}: Struct '{}' has no field '{}'",
                                span.file, span.line, span.col, name, fname
                            )
                        })?;
                    let actual = self.check_expr(fval, Some(&expected))?;
                    if !Self::types_compatible(&expected, &actual, fval) {
                        return Self::err(
                            &fval.span,
                            &format!(
                                "Field '{}' of '{}' expects {:?}, got {:?}",
                                fname, name, expected, actual
                            ),
                        );
                    }
                    Self::set_literal_type(fval, &expected);
                }
                Type::Struct(name.clone())
            }
            ExprKind::ArrayLit(elems) => {
                let elem_hint = match hint {
                    Some(Type::Array(inner, _)) => Some(inner.as_ref()),
                    _ => None,
                };
                let first_ty = self.check_expr(&mut elems[0], elem_hint)?;
                for el in elems.iter_mut().skip(1) {
                    let ety = self.check_expr(el, Some(&first_ty))?;
                    if !Self::types_compatible(&first_ty, &ety, el) {
                        return Self::err(
                            &el.span,
                            &format!("Array element type mismatch: expected {:?}, got {:?}", first_ty, ety),
                        );
                    }
                    Self::set_literal_type(el, &first_ty);
                }
                Type::Array(Box::new(first_ty), elems.len())
            }
            ExprKind::ArrayRepeat { value, len } => {
                let elem_hint = match hint {
                    Some(Type::Array(inner, _)) => Some(inner.as_ref()),
                    _ => None,
                };
                let vty = self.check_expr(value, elem_hint)?;
                let n = self.resolve_array_len(len, &span)?;
                Type::Array(Box::new(vty), n)
            }
        };
        expr.ty = Some(ty.clone());
        Ok(ty)
    }
}
