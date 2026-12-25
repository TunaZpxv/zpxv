<p align="center">
  <img src="assets/zpxv-logo.svg" alt="Zpxv Penguin Mascot and Logo" width="560"/>
</p>

<h1 align="center">Zpxv (<code>.zpx</code>)</h1>

<p align="center">
  <strong>A simple, easy-to-learn programming language that runs as fast as Rust — powered by a penguin.</strong>
</p>

<p align="center">
  <img src="assets/zpxv-promo.gif" alt="Zpxv Animated Showcase" width="760"/>
</p>

---

## Why Zpxv?

- **Simple, Clean Syntax:** Easy to read and write (`let`, `var`, `fn`, `struct`, `for i in 0..10`), without noisy boilerplate or mandatory semicolons.
- **Rust-Level Speed:** No garbage collector. Static type inference and zero-overhead C11 → **LLVM (`clang -O3 -march=native -flto`)** compilation to native machine code.
- **Zero-Cost C FFI (`extern fn`):** Call native C libraries (such as `raylib`) directly without wrapper overhead.
- **Built for Games & Systems:** Includes `std/gfx.zpx` for crisp `320×180` pixel-art games compiled to a single native binary.

---

## Quick Example (`examples/structs.zpx`)

```rust
struct Penguin {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
}

fn swim(p: &mut Penguin, dt: f32) {
    p.x += p.vx * dt
    p.y += p.vy * dt
}

fn main() {
    var p = Penguin { x: 10.0, y: 20.0, vx: 60.0, vy: -15.0 }
    for step in 0..10 {
        swim(&mut p, 0.1)
    }
    print(p.x)
    print(p.y)
}
```

---

## Installation & Quick Start

### Prerequisites
- **Rust** (`cargo`, `rustc`) — to build the compiler
- **Clang** (LLVM) — for native code generation
- **Raylib** *(optional, for graphics/games)*: `brew install raylib` on macOS

### Build the Compiler
```bash
git clone https://github.com/TunaZpxv/zpxv.git
cd zpxv/compiler
cargo build --release
```

### Run Your First `.zpx` Program
```bash
./compiler/target/release/zpxv run examples/hello.zpx
```

---

## Benchmarks: Zpxv vs Rust

Measured on Apple Silicon (`arm64`) comparing `zpxv build --release` against `rustc -C opt-level=3 -C target-cpu=native` via `benchmarks/run.sh` (best of 3 runs):

| Benchmark | Description | Zpxv (ms) | Rust (ms) | Ratio | Output |
| :--- | :--- | ---: | ---: | ---: | ---: |
| `sieve` | Sieve of Eratosthenes up to 10,000,000 | **13.40** | 13.69 | **1.02x** | `664579` |
| `mandelbrot` | 1000×1000×200 `f64` fractal loop | **101.91** | 102.17 | **1.00x** | `55919401` |
| `fib` | Recursive `fib(42)` | **455.24** | 417.99 | **0.92x** | `267914296` |

Run it yourself:
```bash
./benchmarks/run.sh
```

---

## Game Built with Zpxv: Penguin Dive (`game/penguin_dive.zpx`)

An underwater pixel-art arcade game written entirely in **Zpxv (`.zpx`)**!

<p align="center">
  <img src="assets/penguin-game.png" alt="Zpxv Penguin Dive Game" width="720"/>
</p>

### Play the Game
```bash
./compiler/target/release/zpxv run game/penguin_dive.zpx --release --gfx
```
- **Controls:** `WASD` / `Arrow Keys` (or left mouse click) to swim, `Space` / `Shift` to dash underwater.
- **Goal:** Catch mint-teal and rare golden fish to build combos before time runs out.

---

## Documentation

- [1. Installation & First Program](docs/01-installation.md)
- [2. Language Guide](docs/02-language-guide.md)
- [3. C FFI & Graphics (`std/gfx`)](docs/03-c-ffi-and-graphics.md)
- [4. Compiler Architecture & Benchmarks](docs/04-architecture-and-benchmarks.md)

---

## License

[MIT](LICENSE)
