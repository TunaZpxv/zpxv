# 1. Installation & First Program

Zpxv (`.zpx`) is designed to have minimal setup and lightweight dependencies.

## Prerequisites

1. **Rust Toolchain** (`rustc` and `cargo`) to build the compiler
2. **Clang** (included with Xcode Command Line Tools on macOS; `clang` package on Linux)
3. **Raylib** *(only required for graphics and games)*:
   - macOS: `brew install raylib pkg-config`
   - Ubuntu/Debian: `sudo apt install libraylib-dev pkg-config`

## Building the Compiler

```bash
cd zpxv/compiler
cargo build --release
```

The compiled binary is at `compiler/target/release/zpxv`. You can optionally add it to your `PATH`:

```bash
export PATH="$PWD/compiler/target/release:$PATH"
```

## CLI Commands

- `zpxv run <file.zpx>`: Compile and run immediately.
- `zpxv build <file.zpx> [-o out] [--release] [--emit-c] [--gfx]`: Compile to a native binary.
- `zpxv check <file.zpx>`: Run syntax and static type checks only.
- `zpxv version`: Print compiler version.

## Your First Program: `hello.zpx`

```rust
fn main() {
    print("Hello, Zpxv!")
}
```

Run it:
```bash
zpxv run hello.zpx
```
