mod ast;
mod codegen;
mod driver;
mod lexer;
mod parser;
mod token;
mod typecheck;

use std::fs;
use std::path::PathBuf;
use std::process::{self, Command};

use driver::{build, compile_to_c, BuildOptions};

fn print_usage() {
    eprintln!(
        "Zpxv Programming Language Compiler v1.0.0\n\
         Usage:\n  \
         zpxv build <file.zpx> [-o <out>] [--release] [--emit-c] [--emit-obj] [--gfx] [--freestanding] [--target <triple>] [-I <dir>] [-l <lib>]\n  \
         zpxv run <file.zpx> [--release] [--gfx] [-- <args>]\n  \
         zpxv check <file.zpx> [--freestanding]\n  \
         zpxv init <project_name>\n  \
         zpxv version"
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        print_usage();
        process::exit(1);
    }

    match args[0].as_str() {
        "version" | "--version" | "-V" => {
            println!("zpxv 1.0.0");
        }
        "init" => {
            if args.len() < 2 {
                eprintln!("Error: zpxv init <project_name>");
                process::exit(1);
            }
            let name = &args[1];
            let dir = PathBuf::from(name);
            fs::create_dir_all(dir.join("src")).unwrap_or_else(|e| {
                eprintln!("Failed to create project directory: {}", e);
                process::exit(1);
            });
            let toml = format!(
                "[package]\nname = \"{}\"\nversion = \"0.1.0\"\nentry = \"src/main.zpx\"\n",
                name
            );
            let main_zpx = "fn main() {\n    print(\"Hello from Zpxv v1.0!\")\n}\n";
            fs::write(dir.join("zpxv.toml"), toml).unwrap();
            fs::write(dir.join("src/main.zpx"), main_zpx).unwrap();
            println!("Initialized Zpxv project '{}'", name);
        }
        "check" => {
            if args.len() < 2 {
                eprintln!("Error: missing input file");
                process::exit(1);
            }
            let input = PathBuf::from(&args[1]);
            let freestanding = args.iter().any(|a| a == "--freestanding");
            match compile_to_c(&input, freestanding) {
                Ok(_) => println!("OK: {}", input.display()),
                Err(e) => {
                    eprintln!("Error: {}", e);
                    process::exit(1);
                }
            }
        }
        "build" | "run" => {
            let is_run = args[0] == "run";
            if args.len() < 2 {
                eprintln!("Error: missing input file");
                process::exit(1);
            }
            let input = PathBuf::from(&args[1]);
            let mut output: Option<PathBuf> = None;
            let mut release = true;
            let mut emit_c = false;
            let mut emit_obj = false;
            let mut gfx = false;
            let mut freestanding = false;
            let mut target: Option<String> = None;
            let mut include_dirs = Vec::new();
            let mut libs = Vec::new();
            let mut extra_c = Vec::new();
            let mut run_args: Vec<String> = Vec::new();

            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "-o" => { i += 1; output = Some(PathBuf::from(&args[i])); }
                    "--release" => release = true,
                    "--debug" => release = false,
                    "--emit-c" => emit_c = true,
                    "--emit-obj" => emit_obj = true,
                    "--gfx" => gfx = true,
                    "--freestanding" => freestanding = true,
                    "--target" => { i += 1; target = Some(args[i].clone()); }
                    "-I" => { i += 1; include_dirs.push(PathBuf::from(&args[i])); }
                    "-l" => { i += 1; libs.push(args[i].clone()); }
                    "--c" => { i += 1; extra_c.push(PathBuf::from(&args[i])); }
                    "--" => {
                        run_args = args[i + 1..].to_vec();
                        break;
                    }
                    other => {
                        eprintln!("Unknown option: {}", other);
                        process::exit(1);
                    }
                }
                i += 1;
            }

            if is_run && output.is_none() {
                let stem = input.file_stem().and_then(|s| s.to_str()).unwrap_or("zpxv_run");
                output = Some(std::env::temp_dir().join(format!("zpxv_bin_{}_{}", process::id(), stem)));
            }

            let opts = BuildOptions {
                input,
                output,
                release,
                emit_c,
                emit_obj,
                gfx,
                freestanding,
                target,
                include_dirs,
                libs,
                extra_c,
            };

            match build(&opts) {
                Ok(bin) => {
                    if is_run {
                        let status = Command::new(&bin)
                            .args(&run_args)
                            .status()
                            .unwrap_or_else(|e| {
                                eprintln!("Failed to run '{}': {}", bin.display(), e);
                                process::exit(1);
                            });
                        let _ = std::fs::remove_file(&bin);
                        process::exit(status.code().unwrap_or(1));
                    } else {
                        println!("Built: {}", bin.display());
                    }
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                    process::exit(1);
                }
            }
        }
        _ => {
            print_usage();
            process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::codegen::Codegen;
    use crate::lexer::Lexer;
    use crate::parser::Parser;
    use crate::typecheck::TypeChecker;

    fn compile_src(src: &str, freestanding: bool) -> Result<String, String> {
        let mut lexer = Lexer::new("test.zpx", src);
        let tokens = lexer.tokenize()?;
        let mut parser = Parser::new(tokens);
        let mut prog = parser.parse_program()?;
        let mut tc = TypeChecker::new(freestanding);
        tc.check_program(&mut prog)?;
        let cg = Codegen::new(tc.structs, tc.enums, tc.const_ints, freestanding);
        Ok(cg.generate(&prog))
    }

    #[test]
    fn test_basic_arithmetic_and_loops() {
        let src = r#"
            fn main() {
                var sum = 0
                for i in 1..11 {
                    sum += i
                }
                print(sum)
            }
        "#;
        let c = compile_src(src, false).expect("should compile");
        assert!(c.contains("int main(void)"));
        assert!(c.contains("sum += i"));
    }

    #[test]
    fn test_struct_impl_and_method() {
        let src = r#"
            struct Penguin { x: f32, y: f32 }
            impl Penguin {
                fn swim(&mut self, dx: f32) {
                    self.x += dx
                }
            }
            fn main() {
                var p = Penguin { x: 10.0, y: 20.0 }
                p.swim(5.5)
                print(p.x)
            }
        "#;
        let c = compile_src(src, false).expect("should compile");
        assert!(c.contains("Penguin__swim(&"));
    }

    #[test]
    fn test_freestanding_and_raw_pointers() {
        let src = r#"
            @packed
            struct Header { magic: u32, flags: u16 }
            static var G_COUNT: u32 = 0
            @export("kernel_entry")
            fn entry(fb: *mut u32) -> u32 {
                let color: u32 = 0xFF00AA | (1 << 4)
                fb[0] = color
                volatile_write(fb, color)
                G_COUNT += 1
                asm("nop")
                return volatile_read(fb)
            }
        "#;
        let c = compile_src(src, true).expect("should compile freestanding");
        assert!(!c.contains("#include <stdio.h>"));
        assert!(c.contains("kernel_entry"));
        assert!(c.contains("__attribute__((packed))"));
        assert!(c.contains("volatile uint32_t*"));
        assert!(c.contains("__asm__ volatile(\"nop\")"));
    }

    #[test]
    fn test_enum_and_match() {
        let src = r#"
            enum Lang { En, Tr }
            fn main() {
                let l = Lang.Tr
                match l {
                    Lang.En => { print("Hello") }
                    Lang.Tr => { print("Merhaba") }
                    _ => { print("?") }
                }
            }
        "#;
        let c = compile_src(src, false).expect("should compile enum & match");
        assert!(c.contains("Lang_Tr"));
    }

    #[test]
    fn test_immutable_let_error() {
        let src = "fn main() { let x = 5; x = 6 }";
        let err = compile_src(src, false).unwrap_err();
        assert!(err.contains("immutable"));
    }
}
