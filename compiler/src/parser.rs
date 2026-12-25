use crate::ast::*;
use crate::token::{Span, Token, TokenKind};

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    allow_struct_lit: bool,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            pos: 0,
            allow_struct_lit: true,
        }
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }

    fn peek_next(&self) -> Option<&Token> {
        self.tokens.get(self.pos + 1)
    }

    fn advance(&mut self) -> Token {
        let tok = self.peek().clone();
        if !matches!(tok.kind, TokenKind::Eof) {
            self.pos += 1;
        }
        tok
    }

    fn skip_seps(&mut self) {
        while matches!(self.peek().kind, TokenKind::Newline | TokenKind::Semi) {
            self.advance();
        }
    }

    fn skip_newlines(&mut self) {
        while matches!(self.peek().kind, TokenKind::Newline) {
            self.advance();
        }
    }

    fn err<T>(&self, msg: &str) -> Result<T, String> {
        let s = &self.peek().span;
        Err(format!("{}:{}:{}: {}", s.file, s.line, s.col, msg))
    }

    fn expect(&mut self, expected: TokenKind, msg: &str) -> Result<Token, String> {
        if self.peek().kind == expected {
            Ok(self.advance())
        } else {
            self.err(&format!("{} (found {:?})", msg, self.peek().kind))
        }
    }

    fn expect_ident(&mut self, msg: &str) -> Result<(String, Span), String> {
        match self.peek().kind.clone() {
            TokenKind::Ident(name) => {
                let span = self.advance().span;
                Ok((name, span))
            }
            _ => self.err(&format!("{} (found {:?})", msg, self.peek().kind)),
        }
    }

    pub fn parse_program(&mut self) -> Result<Program, String> {
        let mut imports = Vec::new();
        let mut items = Vec::new();

        loop {
            self.skip_seps();
            let mut packed = false;
            let mut export_name: Option<String> = None;

            while matches!(self.peek().kind, TokenKind::At) {
                self.advance();
                let (attr, _) = self.expect_ident("Expected attribute name after '@'")?;
                match attr.as_str() {
                    "packed" => packed = true,
                    "export" => {
                        if matches!(self.peek().kind, TokenKind::LParen) {
                            self.advance();
                            match self.peek().kind.clone() {
                                TokenKind::Str(s) => {
                                    self.advance();
                                    export_name = Some(s);
                                }
                                _ => return self.err("Expected string name in @export(\"...\")"),
                            }
                            self.expect(TokenKind::RParen, "Expected ')' after @export name")?;
                        } else {
                            export_name = Some(String::new()); // use function's own name
                        }
                    }
                    other => return self.err(&format!("Unknown attribute '@{}'", other)),
                }
                self.skip_seps();
            }

            match &self.peek().kind {
                TokenKind::Eof => break,
                TokenKind::Import => {
                    self.advance();
                    match self.peek().kind.clone() {
                        TokenKind::Str(path) => {
                            self.advance();
                            imports.push(path);
                        }
                        _ => return self.err("Expected string path after 'import'"),
                    }
                }
                TokenKind::Const => items.push(Item::Const(self.parse_const()?)),
                TokenKind::Static => items.push(Item::StaticVar(self.parse_static_var()?)),
                TokenKind::Struct => items.push(Item::Struct(self.parse_struct(packed)?)),
                TokenKind::Enum => items.push(Item::Enum(self.parse_enum()?)),
                TokenKind::Impl => items.push(Item::Impl(self.parse_impl()?)),
                TokenKind::Extern => items.push(Item::ExternFn(self.parse_extern_fn()?)),
                TokenKind::Fn => items.push(Item::Fn(self.parse_fn(export_name, None)?)),
                other => {
                    return self.err(&format!(
                        "Expected top-level declaration (fn, struct, enum, impl, const, static, extern, import), found {:?}",
                        other
                    ));
                }
            }
        }

        Ok(Program { imports, items })
    }

    fn parse_type_expr(&mut self) -> Result<TypeExpr, String> {
        match &self.peek().kind {
            TokenKind::Amp => {
                self.advance();
                let is_mut = if matches!(self.peek().kind, TokenKind::Mut) {
                    self.advance();
                    true
                } else {
                    false
                };
                let inner = self.parse_type_expr()?;
                Ok(TypeExpr::Ref(Box::new(inner), is_mut))
            }
            TokenKind::Star => {
                self.advance();
                let is_mut = if matches!(self.peek().kind, TokenKind::Mut) {
                    self.advance();
                    true
                } else {
                    false
                };
                let inner = self.parse_type_expr()?;
                Ok(TypeExpr::Ptr(Box::new(inner), is_mut))
            }
            TokenKind::LBracket => {
                self.advance();
                let elem = self.parse_type_expr()?;
                self.expect(TokenKind::Semi, "Expected ';' in array type [T; N]")?;
                let len = self.parse_array_len()?;
                self.expect(TokenKind::RBracket, "Expected ']' after array type")?;
                Ok(TypeExpr::Array(Box::new(elem), len))
            }
            TokenKind::Ident(_) => {
                let (name, _) = self.expect_ident("Expected type name")?;
                Ok(TypeExpr::Named(name))
            }
            _ => self.err("Expected type"),
        }
    }

    fn parse_array_len(&mut self) -> Result<ArrayLen, String> {
        match self.peek().kind.clone() {
            TokenKind::Int(n) => {
                if n < 0 {
                    return self.err("Array length cannot be negative");
                }
                self.advance();
                Ok(ArrayLen::Lit(n as usize))
            }
            TokenKind::Ident(name) => {
                self.advance();
                Ok(ArrayLen::Const(name))
            }
            _ => self.err("Expected integer literal or constant name for array length"),
        }
    }

    fn parse_const(&mut self) -> Result<ConstDecl, String> {
        let span = self.expect(TokenKind::Const, "Expected 'const'")?.span;
        let (name, _) = self.expect_ident("Expected constant name")?;
        let ty = if matches!(self.peek().kind, TokenKind::Colon) {
            self.advance();
            Some(self.parse_type_expr()?)
        } else {
            None
        };
        self.expect(TokenKind::Eq, "Expected '=' in const declaration")?;
        let value = self.parse_expr()?;
        Ok(ConstDecl { name, ty, value, span })
    }

    fn parse_static_var(&mut self) -> Result<StaticVarDecl, String> {
        let span = self.expect(TokenKind::Static, "Expected 'static'")?.span;
        self.expect(TokenKind::Var, "Expected 'var' after 'static'")?;
        let (name, _) = self.expect_ident("Expected static variable name")?;
        self.expect(TokenKind::Colon, "Expected ':' and type for static var")?;
        let ty = self.parse_type_expr()?;
        self.expect(TokenKind::Eq, "Expected '=' in static var declaration")?;
        let value = self.parse_expr()?;
        Ok(StaticVarDecl { name, ty, value, span })
    }

    fn parse_struct(&mut self, packed: bool) -> Result<StructDecl, String> {
        let span = self.expect(TokenKind::Struct, "Expected 'struct'")?.span;
        let (name, _) = self.expect_ident("Expected struct name")?;
        self.skip_newlines();
        self.expect(TokenKind::LBrace, "Expected '{' after struct name")?;
        let mut fields = Vec::new();
        loop {
            self.skip_seps();
            if matches!(self.peek().kind, TokenKind::RBrace) {
                self.advance();
                break;
            }
            let (fname, fspan) = self.expect_ident("Expected field name")?;
            self.expect(TokenKind::Colon, "Expected ':' after field name")?;
            let fty = self.parse_type_expr()?;
            fields.push(StructField { name: fname, ty: fty, span: fspan });
            if matches!(self.peek().kind, TokenKind::Comma) {
                self.advance();
            } else {
                self.skip_seps();
                if matches!(self.peek().kind, TokenKind::RBrace) {
                    self.advance();
                    break;
                }
            }
        }
        Ok(StructDecl { name, fields, packed, span })
    }

    fn parse_enum(&mut self) -> Result<EnumDecl, String> {
        let span = self.expect(TokenKind::Enum, "Expected 'enum'")?.span;
        let (name, _) = self.expect_ident("Expected enum name")?;
        self.skip_newlines();
        self.expect(TokenKind::LBrace, "Expected '{' after enum name")?;
        let mut variants = Vec::new();
        loop {
            self.skip_seps();
            if matches!(self.peek().kind, TokenKind::RBrace) {
                self.advance();
                break;
            }
            let (vname, _) = self.expect_ident("Expected enum variant name")?;
            let val = if matches!(self.peek().kind, TokenKind::Eq) {
                self.advance();
                let neg = if matches!(self.peek().kind, TokenKind::Minus) {
                    self.advance();
                    true
                } else {
                    false
                };
                match self.peek().kind.clone() {
                    TokenKind::Int(n) => {
                        self.advance();
                        Some(if neg { -n } else { n })
                    }
                    _ => return self.err("Expected integer literal for enum discriminant"),
                }
            } else {
                None
            };
            variants.push((vname, val));
            if matches!(self.peek().kind, TokenKind::Comma) {
                self.advance();
            }
        }
        Ok(EnumDecl { name, variants, span })
    }

    fn parse_impl(&mut self) -> Result<ImplDecl, String> {
        let span = self.expect(TokenKind::Impl, "Expected 'impl'")?.span;
        let (target, _) = self.expect_ident("Expected struct name after 'impl'")?;
        self.skip_newlines();
        self.expect(TokenKind::LBrace, "Expected '{' after impl target")?;
        let mut methods = Vec::new();
        loop {
            self.skip_seps();
            if matches!(self.peek().kind, TokenKind::RBrace) {
                self.advance();
                break;
            }
            methods.push(self.parse_fn(None, Some(&target))?);
        }
        Ok(ImplDecl { target, methods, span })
    }

    fn parse_params(&mut self, self_type: Option<&str>) -> Result<Vec<Param>, String> {
        self.expect(TokenKind::LParen, "Expected '('")?;
        let mut params = Vec::new();
        self.skip_newlines();
        while !matches!(self.peek().kind, TokenKind::RParen) {
            if let Some(st) = self_type {
                if matches!(self.peek().kind, TokenKind::Amp) {
                    let next_is_mut = matches!(self.peek_next().map(|t| &t.kind), Some(TokenKind::Mut));
                    let ident_pos = if next_is_mut { self.pos + 2 } else { self.pos + 1 };
                    if matches!(self.tokens.get(ident_pos).map(|t| &t.kind), Some(TokenKind::Ident(n)) if n == "self") {
                        let span = self.advance().span;
                        let is_mut = if next_is_mut { self.advance(); true } else { false };
                        self.advance(); // self
                        params.push(Param {
                            name: "self".to_string(),
                            ty: TypeExpr::Ref(Box::new(TypeExpr::Named(st.to_string())), is_mut),
                            span,
                        });
                        self.skip_newlines();
                        if matches!(self.peek().kind, TokenKind::Comma) {
                            self.advance();
                            self.skip_newlines();
                            continue;
                        } else {
                            break;
                        }
                    }
                }
            }
            let (name, span) = self.expect_ident("Expected parameter name")?;
            self.expect(TokenKind::Colon, "Expected ':' after parameter name")?;
            let ty = self.parse_type_expr()?;
            params.push(Param { name, ty, span });
            self.skip_newlines();
            if matches!(self.peek().kind, TokenKind::Comma) {
                self.advance();
                self.skip_newlines();
            } else {
                break;
            }
        }
        self.expect(TokenKind::RParen, "Expected ')' after parameters")?;
        Ok(params)
    }

    fn parse_extern_fn(&mut self) -> Result<ExternFnDecl, String> {
        let span = self.expect(TokenKind::Extern, "Expected 'extern'")?.span;
        self.expect(TokenKind::Fn, "Expected 'fn' after 'extern'")?;
        let (name, _) = self.expect_ident("Expected function name")?;
        let params = self.parse_params(None)?;
        let ret_ty = if matches!(self.peek().kind, TokenKind::Arrow) {
            self.advance();
            Some(self.parse_type_expr()?)
        } else {
            None
        };
        Ok(ExternFnDecl { name, params, ret_ty, span })
    }

    fn parse_fn(&mut self, export_name: Option<String>, self_type: Option<&str>) -> Result<FnDecl, String> {
        let span = self.expect(TokenKind::Fn, "Expected 'fn'")?.span;
        let (name, _) = self.expect_ident("Expected function name")?;
        let params = self.parse_params(self_type)?;
        let ret_ty = if matches!(self.peek().kind, TokenKind::Arrow) {
            self.advance();
            Some(self.parse_type_expr()?)
        } else {
            None
        };
        self.skip_newlines();
        let body = self.parse_block()?;
        Ok(FnDecl { name, params, ret_ty, body, export_name, span })
    }

    fn parse_block(&mut self) -> Result<Vec<Stmt>, String> {
        self.expect(TokenKind::LBrace, "Expected '{'")?;
        let mut stmts = Vec::new();
        loop {
            self.skip_seps();
            if matches!(self.peek().kind, TokenKind::RBrace) {
                self.advance();
                break;
            }
            if matches!(self.peek().kind, TokenKind::Eof) {
                return self.err("Unexpected end of file inside block");
            }
            stmts.push(self.parse_stmt()?);
        }
        Ok(stmts)
    }

    fn parse_stmt(&mut self) -> Result<Stmt, String> {
        match &self.peek().kind {
            TokenKind::Let | TokenKind::Var => {
                let tok = self.advance();
                let mutable = matches!(tok.kind, TokenKind::Var);
                let (name, _) = self.expect_ident("Expected variable name")?;
                let ty = if matches!(self.peek().kind, TokenKind::Colon) {
                    self.advance();
                    Some(self.parse_type_expr()?)
                } else {
                    None
                };
                self.expect(TokenKind::Eq, "Expected '=' in variable declaration")?;
                let value = self.parse_expr()?;
                Ok(Stmt::Let { name, mutable, ty, value, span: tok.span })
            }
            TokenKind::If => self.parse_if(),
            TokenKind::Match => self.parse_match(),
            TokenKind::While => self.parse_while(),
            TokenKind::For => self.parse_for(),
            TokenKind::Return => {
                let span = self.advance().span;
                let value = if matches!(
                    self.peek().kind,
                    TokenKind::Newline | TokenKind::Semi | TokenKind::RBrace | TokenKind::Eof
                ) {
                    None
                } else {
                    Some(self.parse_expr()?)
                };
                Ok(Stmt::Return { value, span })
            }
            TokenKind::Break => Ok(Stmt::Break(self.advance().span)),
            TokenKind::Continue => Ok(Stmt::Continue(self.advance().span)),
            _ => {
                let expr = self.parse_expr()?;
                let op = match self.peek().kind {
                    TokenKind::Eq => Some(AssignOp::Assign),
                    TokenKind::PlusEq => Some(AssignOp::AddAssign),
                    TokenKind::MinusEq => Some(AssignOp::SubAssign),
                    TokenKind::StarEq => Some(AssignOp::MulAssign),
                    TokenKind::SlashEq => Some(AssignOp::DivAssign),
                    TokenKind::PercentEq => Some(AssignOp::ModAssign),
                    TokenKind::AmpEq => Some(AssignOp::AndAssign),
                    TokenKind::PipeEq => Some(AssignOp::OrAssign),
                    TokenKind::CaretEq => Some(AssignOp::XorAssign),
                    TokenKind::ShlEq => Some(AssignOp::ShlAssign),
                    TokenKind::ShrEq => Some(AssignOp::ShrAssign),
                    _ => None,
                };
                if let Some(op) = op {
                    let span = self.advance().span;
                    let value = self.parse_expr()?;
                    Ok(Stmt::Assign { target: expr, op, value, span })
                } else {
                    Ok(Stmt::Expr(expr))
                }
            }
        }
    }

    fn parse_if(&mut self) -> Result<Stmt, String> {
        let span = self.expect(TokenKind::If, "Expected 'if'")?.span;
        let prev = self.allow_struct_lit;
        self.allow_struct_lit = false;
        let cond = self.parse_expr()?;
        self.allow_struct_lit = prev;
        self.skip_newlines();
        let then_body = self.parse_block()?;
        self.skip_newlines();
        let else_body = if matches!(self.peek().kind, TokenKind::Else) {
            self.advance();
            self.skip_newlines();
            if matches!(self.peek().kind, TokenKind::If) {
                Some(vec![self.parse_if()?])
            } else {
                Some(self.parse_block()?)
            }
        } else {
            None
        };
        Ok(Stmt::If { cond, then_body, else_body, span })
    }

    fn parse_match(&mut self) -> Result<Stmt, String> {
        let span = self.expect(TokenKind::Match, "Expected 'match'")?.span;
        let prev = self.allow_struct_lit;
        self.allow_struct_lit = false;
        let expr = self.parse_expr()?;
        self.allow_struct_lit = prev;
        self.skip_newlines();
        self.expect(TokenKind::LBrace, "Expected '{' after match expression")?;
        let mut arms = Vec::new();
        loop {
            self.skip_seps();
            if matches!(self.peek().kind, TokenKind::RBrace) {
                self.advance();
                break;
            }
            let arm_span = self.peek().span.clone();
            let pattern = if matches!(&self.peek().kind, TokenKind::Ident(n) if n == "_") {
                self.advance();
                None
            } else {
                Some(self.parse_expr()?)
            };
            self.expect(TokenKind::FatArrow, "Expected '=>' in match arm")?;
            self.skip_newlines();
            let body = if matches!(self.peek().kind, TokenKind::LBrace) {
                self.parse_block()?
            } else {
                vec![self.parse_stmt()?]
            };
            arms.push(MatchArm { pattern, body, span: arm_span });
            if matches!(self.peek().kind, TokenKind::Comma) {
                self.advance();
            }
        }
        Ok(Stmt::Match { expr, arms, span })
    }

    fn parse_while(&mut self) -> Result<Stmt, String> {
        let span = self.expect(TokenKind::While, "Expected 'while'")?.span;
        let prev = self.allow_struct_lit;
        self.allow_struct_lit = false;
        let cond = self.parse_expr()?;
        self.allow_struct_lit = prev;
        self.skip_newlines();
        let body = self.parse_block()?;
        Ok(Stmt::While { cond, body, span })
    }

    fn parse_for(&mut self) -> Result<Stmt, String> {
        let span = self.expect(TokenKind::For, "Expected 'for'")?.span;
        let (var, _) = self.expect_ident("Expected loop variable name")?;
        self.expect(TokenKind::In, "Expected 'in' after loop variable")?;
        let prev = self.allow_struct_lit;
        self.allow_struct_lit = false;
        let start = self.parse_expr()?;
        self.expect(TokenKind::DotDot, "Expected '..' in for range")?;
        let end = self.parse_expr()?;
        self.allow_struct_lit = prev;
        self.skip_newlines();
        let body = self.parse_block()?;
        Ok(Stmt::For { var, start, end, body, span })
    }

    fn parse_expr(&mut self) -> Result<Expr, String> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_and()?;
        while matches!(self.peek().kind, TokenKind::OrOr) {
            let span = self.advance().span;
            self.skip_newlines();
            let right = self.parse_and()?;
            left = Expr { kind: ExprKind::Binary { op: BinOp::Or, left: Box::new(left), right: Box::new(right) }, span, ty: None };
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_bitor()?;
        while matches!(self.peek().kind, TokenKind::AndAnd) {
            let span = self.advance().span;
            self.skip_newlines();
            let right = self.parse_bitor()?;
            left = Expr { kind: ExprKind::Binary { op: BinOp::And, left: Box::new(left), right: Box::new(right) }, span, ty: None };
        }
        Ok(left)
    }

    fn parse_bitor(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_bitxor()?;
        while matches!(self.peek().kind, TokenKind::Pipe) {
            let span = self.advance().span;
            self.skip_newlines();
            let right = self.parse_bitxor()?;
            left = Expr { kind: ExprKind::Binary { op: BinOp::BitOr, left: Box::new(left), right: Box::new(right) }, span, ty: None };
        }
        Ok(left)
    }

    fn parse_bitxor(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_bitand()?;
        while matches!(self.peek().kind, TokenKind::Caret) {
            let span = self.advance().span;
            self.skip_newlines();
            let right = self.parse_bitand()?;
            left = Expr { kind: ExprKind::Binary { op: BinOp::BitXor, left: Box::new(left), right: Box::new(right) }, span, ty: None };
        }
        Ok(left)
    }

    fn parse_bitand(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_eq()?;
        while matches!(self.peek().kind, TokenKind::Amp) {
            let span = self.advance().span;
            self.skip_newlines();
            let right = self.parse_eq()?;
            left = Expr { kind: ExprKind::Binary { op: BinOp::BitAnd, left: Box::new(left), right: Box::new(right) }, span, ty: None };
        }
        Ok(left)
    }

    fn parse_eq(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_cmp()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::EqEq => BinOp::Eq,
                TokenKind::NotEq => BinOp::NotEq,
                _ => break,
            };
            let span = self.advance().span;
            self.skip_newlines();
            let right = self.parse_cmp()?;
            left = Expr { kind: ExprKind::Binary { op, left: Box::new(left), right: Box::new(right) }, span, ty: None };
        }
        Ok(left)
    }

    fn parse_cmp(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_shift()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Lt => BinOp::Lt,
                TokenKind::LtEq => BinOp::LtEq,
                TokenKind::Gt => BinOp::Gt,
                TokenKind::GtEq => BinOp::GtEq,
                _ => break,
            };
            let span = self.advance().span;
            self.skip_newlines();
            let right = self.parse_shift()?;
            left = Expr { kind: ExprKind::Binary { op, left: Box::new(left), right: Box::new(right) }, span, ty: None };
        }
        Ok(left)
    }

    fn parse_shift(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_add()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Shl => BinOp::Shl,
                TokenKind::Shr => BinOp::Shr,
                _ => break,
            };
            let span = self.advance().span;
            self.skip_newlines();
            let right = self.parse_add()?;
            left = Expr { kind: ExprKind::Binary { op, left: Box::new(left), right: Box::new(right) }, span, ty: None };
        }
        Ok(left)
    }

    fn parse_add(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_mul()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Plus => BinOp::Add,
                TokenKind::Minus => BinOp::Sub,
                _ => break,
            };
            let span = self.advance().span;
            self.skip_newlines();
            let right = self.parse_mul()?;
            left = Expr { kind: ExprKind::Binary { op, left: Box::new(left), right: Box::new(right) }, span, ty: None };
        }
        Ok(left)
    }

    fn parse_mul(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_cast()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Star => BinOp::Mul,
                TokenKind::Slash => BinOp::Div,
                TokenKind::Percent => BinOp::Mod,
                _ => break,
            };
            let span = self.advance().span;
            self.skip_newlines();
            let right = self.parse_cast()?;
            left = Expr { kind: ExprKind::Binary { op, left: Box::new(left), right: Box::new(right) }, span, ty: None };
        }
        Ok(left)
    }

    fn parse_cast(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_unary()?;
        while matches!(self.peek().kind, TokenKind::As) {
            let span = self.advance().span;
            let ty = self.parse_type_expr()?;
            expr = Expr { kind: ExprKind::Cast { expr: Box::new(expr), ty }, span, ty: None };
        }
        Ok(expr)
    }

    fn parse_unary(&mut self) -> Result<Expr, String> {
        match self.peek().kind {
            TokenKind::Minus => {
                let span = self.advance().span;
                let expr = self.parse_unary()?;
                Ok(Expr { kind: ExprKind::Unary { op: UnOp::Neg, expr: Box::new(expr) }, span, ty: None })
            }
            TokenKind::Bang => {
                let span = self.advance().span;
                let expr = self.parse_unary()?;
                Ok(Expr { kind: ExprKind::Unary { op: UnOp::Not, expr: Box::new(expr) }, span, ty: None })
            }
            TokenKind::Tilde => {
                let span = self.advance().span;
                let expr = self.parse_unary()?;
                Ok(Expr { kind: ExprKind::Unary { op: UnOp::BitNot, expr: Box::new(expr) }, span, ty: None })
            }
            TokenKind::Star => {
                let span = self.advance().span;
                let expr = self.parse_unary()?;
                Ok(Expr { kind: ExprKind::Unary { op: UnOp::Deref, expr: Box::new(expr) }, span, ty: None })
            }
            TokenKind::Amp => {
                let span = self.advance().span;
                let is_mut = if matches!(self.peek().kind, TokenKind::Mut) {
                    self.advance();
                    true
                } else {
                    false
                };
                let expr = self.parse_unary()?;
                Ok(Expr { kind: ExprKind::AddrOf { is_mut, expr: Box::new(expr) }, span, ty: None })
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_postfix(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_primary()?;
        loop {
            match self.peek().kind {
                TokenKind::LBracket => {
                    let span = self.advance().span;
                    let index = self.parse_expr()?;
                    self.expect(TokenKind::RBracket, "Expected ']'")?;
                    expr = Expr { kind: ExprKind::Index { target: Box::new(expr), index: Box::new(index) }, span, ty: None };
                }
                TokenKind::Dot => {
                    let span = self.advance().span;
                    let (field, _) = self.expect_ident("Expected field or method name after '.'")?;
                    if matches!(self.peek().kind, TokenKind::LParen) {
                        self.advance();
                        let mut args = Vec::new();
                        self.skip_newlines();
                        while !matches!(self.peek().kind, TokenKind::RParen) {
                            let prev = self.allow_struct_lit;
                            self.allow_struct_lit = true;
                            args.push(self.parse_expr()?);
                            self.allow_struct_lit = prev;
                            self.skip_newlines();
                            if matches!(self.peek().kind, TokenKind::Comma) {
                                self.advance();
                                self.skip_newlines();
                            } else {
                                break;
                            }
                        }
                        self.expect(TokenKind::RParen, "Expected ')' after method arguments")?;
                        expr = Expr { kind: ExprKind::MethodCall { target: Box::new(expr), method: field, args }, span, ty: None };
                    } else {
                        expr = Expr { kind: ExprKind::Field { target: Box::new(expr), field }, span, ty: None };
                    }
                }
                _ => break,
            }
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, String> {
        let tok = self.peek().clone();
        match tok.kind {
            TokenKind::Int(v) => {
                self.advance();
                Ok(Expr { kind: ExprKind::Int(v), span: tok.span, ty: None })
            }
            TokenKind::Float(v) => {
                self.advance();
                Ok(Expr { kind: ExprKind::Float(v), span: tok.span, ty: None })
            }
            TokenKind::Str(v) => {
                self.advance();
                Ok(Expr { kind: ExprKind::Str(v), span: tok.span, ty: None })
            }
            TokenKind::Bool(v) => {
                self.advance();
                Ok(Expr { kind: ExprKind::Bool(v), span: tok.span, ty: None })
            }
            TokenKind::Null => {
                self.advance();
                Ok(Expr { kind: ExprKind::Null, span: tok.span, ty: None })
            }
            TokenKind::Ident(name) => {
                self.advance();
                if matches!(self.peek().kind, TokenKind::LParen) {
                    self.advance();
                    let mut args = Vec::new();
                    self.skip_newlines();
                    while !matches!(self.peek().kind, TokenKind::RParen) {
                        let prev = self.allow_struct_lit;
                        self.allow_struct_lit = true;
                        args.push(self.parse_expr()?);
                        self.allow_struct_lit = prev;
                        self.skip_newlines();
                        if matches!(self.peek().kind, TokenKind::Comma) {
                            self.advance();
                            self.skip_newlines();
                        } else {
                            break;
                        }
                    }
                    self.expect(TokenKind::RParen, "Expected ')' after call arguments")?;
                    Ok(Expr { kind: ExprKind::Call { callee: name, args }, span: tok.span, ty: None })
                } else if self.allow_struct_lit
                    && matches!(self.peek().kind, TokenKind::LBrace)
                    && matches!(
                        self.peek_next().map(|t| &t.kind),
                        Some(TokenKind::Ident(_)) | Some(TokenKind::RBrace) | Some(TokenKind::Newline)
                    )
                {
                    self.advance();
                    let mut fields = Vec::new();
                    loop {
                        self.skip_seps();
                        if matches!(self.peek().kind, TokenKind::RBrace) {
                            self.advance();
                            break;
                        }
                        let (fname, _) = self.expect_ident("Expected struct field name")?;
                        self.expect(TokenKind::Colon, "Expected ':' after field name")?;
                        let val = self.parse_expr()?;
                        fields.push((fname, val));
                        if matches!(self.peek().kind, TokenKind::Comma) {
                            self.advance();
                        } else {
                            self.skip_seps();
                            if matches!(self.peek().kind, TokenKind::RBrace) {
                                self.advance();
                                break;
                            }
                        }
                    }
                    Ok(Expr { kind: ExprKind::StructLit { name, fields }, span: tok.span, ty: None })
                } else {
                    Ok(Expr { kind: ExprKind::Ident(name), span: tok.span, ty: None })
                }
            }
            TokenKind::LParen => {
                self.advance();
                self.skip_newlines();
                let prev = self.allow_struct_lit;
                self.allow_struct_lit = true;
                let expr = self.parse_expr()?;
                self.allow_struct_lit = prev;
                self.skip_newlines();
                self.expect(TokenKind::RParen, "Expected ')'")?;
                Ok(expr)
            }
            TokenKind::LBracket => {
                self.advance();
                self.skip_newlines();
                if matches!(self.peek().kind, TokenKind::RBracket) {
                    return self.err("Empty array literal is not supported");
                }
                let first = self.parse_expr()?;
                if matches!(self.peek().kind, TokenKind::Semi) {
                    self.advance();
                    let len = self.parse_array_len()?;
                    self.skip_newlines();
                    self.expect(TokenKind::RBracket, "Expected ']'")?;
                    Ok(Expr { kind: ExprKind::ArrayRepeat { value: Box::new(first), len }, span: tok.span, ty: None })
                } else {
                    let mut elems = vec![first];
                    self.skip_newlines();
                    while matches!(self.peek().kind, TokenKind::Comma) {
                        self.advance();
                        self.skip_newlines();
                        if matches!(self.peek().kind, TokenKind::RBracket) {
                            break;
                        }
                        elems.push(self.parse_expr()?);
                        self.skip_newlines();
                    }
                    self.expect(TokenKind::RBracket, "Expected ']'")?;
                    Ok(Expr { kind: ExprKind::ArrayLit(elems), span: tok.span, ty: None })
                }
            }
            _ => self.err(&format!("Unexpected token {:?} in expression", tok.kind)),
        }
    }
}
