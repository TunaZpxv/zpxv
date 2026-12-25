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
    pub emit_obj: bool,
    pub gfx: bool,
    pub freestanding: bool,
    pub target: Option<String>,
    pub include_dirs: Vec<PathBuf>,
    pub libs: Vec<String>,
    pub extra_c: Vec<PathBuf>,
}

pub struct CompiledUnit {
    pub c_code: String,
    pub uses_gfx: bool,
    pub uses_std_net: bool,
    pub uses_sqlite: bool,
    pub uses_ws: bool,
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
    unit: &mut CompiledUnit,
) -> Result<(), String> {
    let canon = file.canonicalize().unwrap_or_else(|_| file.to_path_buf());
    if visited.contains(&canon) {
        return Ok(());
    }
    visited.insert(canon.clone());

    if let Some(name) = canon.file_name().and_then(|n| n.to_str()) {
        match name {
            "gfx.zpx" => unit.uses_gfx = true,
            "http.zpx" | "discord.zpx" | "os.zpx" => unit.uses_std_net = true,
            "sqlite.zpx" => unit.uses_sqlite = true,
            "ws.zpx" => unit.uses_ws = true,
            _ => {}
        }
    }

    let src = fs::read_to_string(&canon)
        .map_err(|e| format!("Failed to read '{}': {}", canon.display(), e))?;
    let mut lexer = Lexer::new(&canon.display().to_string(), &src);
    let tokens = lexer.tokenize()?;
    let mut parser = Parser::new(tokens);
    let prog = parser.parse_program()?;

    for imp in &prog.imports {
        let imp_path = resolve_import(&canon, imp, project_root)?;
        load_recursive(&imp_path, project_root, visited, items, unit)?;
    }

    items.extend(prog.items);
    Ok(())
}

pub fn compile_to_c(input: &Path, freestanding: bool) -> Result<CompiledUnit, String> {
    let project_root = find_project_root(input)
        .or_else(|| std::env::current_dir().ok().and_then(|d| find_project_root(&d)));
    let mut visited = HashSet::new();
    let mut all_items = Vec::new();
    let mut unit = CompiledUnit {
        c_code: String::new(),
        uses_gfx: false,
        uses_std_net: false,
        uses_sqlite: false,
        uses_ws: false,
    };

    load_recursive(input, project_root.as_deref(), &mut visited, &mut all_items, &mut unit)?;

    let mut combined = Program {
        imports: Vec::new(),
        items: all_items,
    };

    let mut checker = TypeChecker::new(freestanding);
    checker.check_program(&mut combined)?;

    let codegen = Codegen::new(checker.structs, checker.enums, checker.const_ints, freestanding);
    unit.c_code = codegen.generate(&combined);

    Ok(unit)
}

pub fn build(opts: &BuildOptions) -> Result<PathBuf, String> {
    let unit = compile_to_c(&opts.input, opts.freestanding)?;
    let out_path = opts.output.clone().unwrap_or_else(|| {
        let mut p = opts.input.clone();
        if opts.emit_obj {
            p.set_extension("o");
        } else {
            p.set_extension("");
        }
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
        opts.input.file_stem().and_then(|s| s.to_str()).unwrap_or("out")
    ));
    fs::write(&tmp_c, &unit.c_code)
        .map_err(|e| format!("Failed to write temp C file: {}", e))?;

    let mut cmd = Command::new("clang");
    cmd.args(["-std=c11", "-Wno-parentheses-equality", "-Wno-unused-function", "-ffp-contract=off"]);

    if let Some(target) = &opts.target {
        cmd.arg(format!("--target={}", target));
    }

    if opts.freestanding {
        cmd.args(["-ffreestanding", "-fno-stack-protector", "-fno-builtin", "-fno-pie"]);
    }

    if opts.release {
        cmd.arg("-O2");
        if !opts.freestanding && opts.target.is_none() {
            cmd.args(["-O3", "-march=native", "-flto"]);
        }
    } else {
        cmd.arg("-O1");
    }

    if opts.emit_obj {
        cmd.arg("-c");
    }

    cmd.arg(&tmp_c);
    for cfile in &opts.extra_c {
        cmd.arg(cfile);
    }
    for inc in &opts.include_dirs {
        cmd.arg(format!("-I{}", inc.display()));
    }

    let root = find_project_root(&opts.input)
        .or_else(|| std::env::current_dir().ok().and_then(|d| find_project_root(&d)));

    if !opts.freestanding && !opts.emit_obj {
        if let Some(ref r) = root {
            let rt_dir = r.join("runtime");
            if (opts.gfx || unit.uses_gfx) && rt_dir.join("zpxv_gfx.c").exists() {
                cmd.arg(rt_dir.join("zpxv_gfx.c"));
                cmd.arg(format!("-I{}", rt_dir.display()));
                let pkg = Command::new("pkg-config")
                    .args(["--cflags", "--libs", "raylib"])
                    .output()
                    .map_err(|e| format!("Failed to invoke pkg-config for raylib: {}", e))?;
                if !pkg.status.success() {
                    return Err("raylib not found via pkg-config. Install with: brew install raylib".to_string());
                }
                for flag in String::from_utf8_lossy(&pkg.stdout).split_whitespace() {
                    cmd.arg(flag);
                }
            }

            if (unit.uses_std_net || unit.uses_sqlite || unit.uses_ws) && rt_dir.join("zpxv_std.c").exists() {
                cmd.arg(rt_dir.join("zpxv_std.c"));
                cmd.arg(format!("-I{}", rt_dir.display()));
                if unit.uses_std_net {
                    cmd.arg("-lcurl");
                }
                if unit.uses_sqlite {
                    cmd.arg("-lsqlite3");
                }
                if unit.uses_ws {
                    if let Ok(pkg) = Command::new("pkg-config").args(["--cflags", "--libs", "openssl"]).output() {
                        if pkg.status.success() {
                            for flag in String::from_utf8_lossy(&pkg.stdout).split_whitespace() {
                                cmd.arg(flag);
                            }
                        } else {
                            cmd.args(["-lssl", "-lcrypto"]);
                        }
                    }
                }
                cmd.arg("-lpthread");
            }
        }
        cmd.arg("-lm");
    }

    for lib in &opts.libs {
        cmd.arg(format!("-l{}", lib));
    }

    cmd.arg("-o").arg(&out_path);

    let status = cmd.status().map_err(|e| format!("Failed to invoke clang: {}", e))?;
    let _ = fs::remove_file(&tmp_c);

    if !status.success() {
        return Err("C compilation with clang failed".to_string());
    }

    Ok(out_path)
}
