mod ast;
mod codegen;
mod driver;
mod lexer;
mod parser;
mod token;
mod typecheck;

use std::path::PathBuf;
use std::process::{self, Command};

use driver::{build, compile_to_c, BuildOptions};

fn print_usage() {
    eprintln!(
        "Zpxv Programming Language Compiler v0.1.0\n\
         Usage:\n  \
         zpxv build <file.zpx> [-o <out>] [--release] [--emit-c] [--gfx]\n  \
         zpxv run <file.zpx> [--release] [--gfx] [-- <args>]\n  \
         zpxv check <file.zpx>\n  \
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
            println!("zpxv 0.1.0");
        }
        "check" => {
            if args.len() < 2 {
                eprintln!("Error: missing input file");
                process::exit(1);
            }
            let input = PathBuf::from(&args[1]);
            match compile_to_c(&input) {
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
            let mut gfx = false;
            let mut run_args: Vec<String> = Vec::new();

            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "-o" => {
                        i += 1;
                        if i >= args.len() {
                            eprintln!("Error: -o requires a path");
                            process::exit(1);
                        }
                        output = Some(PathBuf::from(&args[i]));
                    }
                    "--release" => release = true,
                    "--debug" => release = false,
                    "--emit-c" => emit_c = true,
                    "--gfx" => gfx = true,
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
                let stem = input
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("zpxv_run");
                output = Some(std::env::temp_dir().join(format!("zpxv_bin_{}_{}", process::id(), stem)));
            }

            let opts = BuildOptions {
                input,
                output,
                release,
                emit_c,
                gfx,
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

    fn compile_src(src: &str) -> Result<String, String> {
        let mut lexer = Lexer::new("test.zpx", src);
        let tokens = lexer.tokenize()?;
        let mut parser = Parser::new(tokens);
        let mut prog = parser.parse_program()?;
        let mut tc = TypeChecker::new();
        tc.check_program(&mut prog)?;
        let cg = Codegen::new(tc.structs, tc.const_ints);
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
        let c = compile_src(src).expect("should compile");
        assert!(c.contains("int main(void)"));
        assert!(c.contains("sum += i"));
    }

    #[test]
    fn test_struct_and_mut_ref() {
        let src = r#"
            struct Penguin {
                x: f32,
                y: f32,
            }

            fn swim(p: &mut Penguin, dx: f32) {
                p.x += dx
            }

            fn main() {
                var p = Penguin { x: 10.0, y: 20.0 }
                swim(&mut p, 5.5)
                print(p.x)
            }
        "#;
        let c = compile_src(src).expect("should compile");
        assert!(c.contains("p->x += dx"));
    }

    #[test]
    fn test_immutable_let_error() {
        let src = r#"
            fn main() {
                let x = 5
                x = 6
            }
        "#;
        let err = compile_src(src).unwrap_err();
        assert!(err.contains("immutable"));
    }

    #[test]
    fn test_type_mismatch_error() {
        let src = r#"
            fn main() {
                let x: i32 = "hello"
            }
        "#;
        let err = compile_src(src).unwrap_err();
        assert!(err.contains("Type mismatch"));
    }

    #[test]
    fn test_const_array_size() {
        let src = r#"
            const N: i32 = 8
            fn main() {
                var arr: [i32; N] = [0; N]
                arr[0] = 42
                print(arr[0])
            }
        "#;
        let c = compile_src(src).expect("should compile");
        assert!(c.contains("#define N (8)"));
        assert!(c.contains("int32_t arr[8]"));
    }
}
