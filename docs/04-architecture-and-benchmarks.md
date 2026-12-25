# 4. Compiler Architecture & Benchmarks

## Compilation Pipeline

The Zpxv compiler (`compiler/`) is written in Rust and compiles `.zpx` source files through five stages:

1. **Lexer (`lexer.rs`):** Tokenizes source files with file/line/column spans.
2. **Parser (`parser.rs`):** Builds an AST using recursive-descent and precedence climbing.
3. **Type Checker (`typecheck.rs`):** Performs static type inference, immutability checks (`let` vs `var`), and reference validation.
4. **Codegen (`codegen.rs`):** Emits clean, garbage-collector-free C11 (`--emit-c` to inspect).
5. **LLVM Backend (`driver.rs`):** Compiles emitted code with `clang -std=c11 -O3 -march=native -flto` directly to native machine code.

## Why Is Zpxv as Fast as Rust?

Rust (`rustc`) relies on **LLVM** for code generation and optimization. Zpxv targets the same **LLVM optimization pipeline** via `clang -O3 -flto` with zero runtime overhead, no garbage collector pauses, and stack/value semantics.

## Benchmark Methodology

`benchmarks/run.sh` compiles:
- Zpxv programs with `zpxv build --release`
- Rust programs with `rustc -C opt-level=3 -C target-cpu=native`

It verifies identical outputs between both binaries and reports the best runtime out of 3 runs in milliseconds.
