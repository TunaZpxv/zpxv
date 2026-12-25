use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::ast::{Item, Program};
use crate::codegen::Codegen;
use crate::lexer::Lexer;
use crate::parser::Parser;
use crate::typecheck::TypeChecker;

pub struct BuildOptions {
    pub input: PathBuf,
    pub output: Option<PathBuf>,
    pub release: bool,
    pub emit_c: bool,
    pub gfx: bool,
}

pub struct CompiledUnit {
    pub c_code: String,
    pub uses_gfx: bool,
}

fn find_project_root(start: &Path) -> Option<PathBuf> {
    let mut cur = if start.is_file() {
        start.parent()?.to_path_buf()
    } else {
        start.to_path_buf()
    };
    loop {
        if cur.join("std").is_dir() || cur.join("runtime").is_dir() {
            return Some(cur);
        }
        if !cur.pop() {
            return None;
        }
    }
}

fn resolve_import(current_file: &Path, import_path: &str, project_root: Option<&Path>) -> Result<PathBuf, String> {
    if let Some(parent) = current_file.parent() {
        let rel = parent.join(import_path);
        if rel.exists() {
            return Ok(rel.canonicalize().unwrap_or(rel));
        }
    }
    if let Some(root) = project_root {
        let from_root = root.join(import_path);
        if from_root.exists() {
            return Ok(from_root.canonicalize().unwrap_or(from_root));
        }
    }
    let cwd_rel = PathBuf::from(import_path);
    if cwd_rel.exists() {
        return Ok(cwd_rel.canonicalize().unwrap_or(cwd_rel));
    }
    Err(format!(
        "Cannot resolve import '{}' from '{}'",
        import_path,
        current_file.display()
    ))
}

fn load_recursive(
    file: &Path,
    project_root: Option<&Path>,
    visited: &mut HashSet<PathBuf>,
    items: &mut Vec<Item>,
    uses_gfx: &mut bool,
) -> Result<(), String> {
    let canon = file.canonicalize().unwrap_or_else(|_| file.to_path_buf());
    if visited.contains(&canon) {
        return Ok(());
    }
    visited.insert(canon.clone());

    if canon
        .file_name()
        .and_then(|n| n.to_str())
        .map_or(false, |n| n == "gfx.zpx")
    {
        *uses_gfx = true;
    }

    let src = fs::read_to_string(&canon)
        .map_err(|e| format!("Failed to read '{}': {}", canon.display(), e))?;
    let mut lexer = Lexer::new(&canon.display().to_string(), &src);
    let tokens = lexer.tokenize()?;
    let mut parser = Parser::new(tokens);
    let prog = parser.parse_program()?;

    for imp in &prog.imports {
        let imp_path = resolve_import(&canon, imp, project_root)?;
        load_recursive(&imp_path, project_root, visited, items, uses_gfx)?;
    }

    items.extend(prog.items);
    Ok(())
}

pub fn compile_to_c(input: &Path) -> Result<CompiledUnit, String> {
    let project_root = find_project_root(input)
        .or_else(|| std::env::current_dir().ok().and_then(|d| find_project_root(&d)));
    let mut visited = HashSet::new();
    let mut all_items = Vec::new();
    let mut uses_gfx = false;

    load_recursive(
        input,
        project_root.as_deref(),
        &mut visited,
        &mut all_items,
        &mut uses_gfx,
    )?;

    let mut combined = Program {
        imports: Vec::new(),
        items: all_items,
    };

    let mut checker = TypeChecker::new();
    checker.check_program(&mut combined)?;

    let codegen = Codegen::new(checker.structs, checker.const_ints);
    let c_code = codegen.generate(&combined);

    Ok(CompiledUnit { c_code, uses_gfx })
}

pub fn build(opts: &BuildOptions) -> Result<PathBuf, String> {
    let unit = compile_to_c(&opts.input)?;
    let out_path = opts.output.clone().unwrap_or_else(|| {
        let mut p = opts.input.clone();
        p.set_extension("");
        p
    });

    if opts.emit_c {
        let mut c_out = out_path.clone();
        c_out.set_extension("c");
        fs::write(&c_out, &unit.c_code)
            .map_err(|e| format!("Failed to write C file '{}': {}", c_out.display(), e))?;
    }

    let tmp_c = std::env::temp_dir().join(format!(
        "zpxv_{}_{}.c",
        std::process::id(),
        opts.input
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("out")
    ));
    fs::write(&tmp_c, &unit.c_code)
        .map_err(|e| format!("Failed to write temp C file: {}", e))?;

    let mut cmd = Command::new("clang");
    cmd.args(["-std=c11", "-Wno-parentheses-equality", "-ffp-contract=off"]);
    if opts.release {
        cmd.args(["-O3", "-march=native", "-flto"]);
    } else {
        cmd.args(["-O2"]);
    }
    cmd.arg(&tmp_c);

    let enable_gfx = opts.gfx || unit.uses_gfx;
    if enable_gfx {
        let root = find_project_root(&opts.input)
            .or_else(|| std::env::current_dir().ok().and_then(|d| find_project_root(&d)))
            .ok_or_else(|| "Cannot locate runtime/ directory for --gfx".to_string())?;
        let gfx_c = root.join("runtime").join("zpxv_gfx.c");
        if !gfx_c.exists() {
            return Err(format!("Missing graphics runtime at '{}'", gfx_c.display()));
        }
        cmd.arg(gfx_c);
        cmd.arg(format!("-I{}", root.join("runtime").display()));

        let pkg = Command::new("pkg-config")
            .args(["--cflags", "--libs", "raylib"])
            .output()
            .map_err(|e| format!("Failed to invoke pkg-config for raylib: {}", e))?;
        if !pkg.status.success() {
            return Err("raylib not found via pkg-config. Install with: brew install raylib".to_string());
        }
        let flags = String::from_utf8_lossy(&pkg.stdout);
        for flag in flags.split_whitespace() {
            cmd.arg(flag);
        }
    }

    cmd.arg("-lm");
    cmd.arg("-o").arg(&out_path);

    let status = cmd
        .status()
        .map_err(|e| format!("Failed to invoke clang: {}", e))?;
    let _ = fs::remove_file(&tmp_c);

    if !status.success() {
        return Err("C compilation with clang failed".to_string());
    }

    Ok(out_path)
}
