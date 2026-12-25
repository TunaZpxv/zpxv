<p align="center">
  <img src="assets/zpxv-logo.svg" alt="Zpxv Penguin Mascot and Logo" width="560"/>
</p>

<h1 align="center">Zpxv (<code>.zpx</code>) v1.0</h1>

<p align="center">
  <strong>A full-featured, simple programming language that runs as fast as Rust — from operating systems to web backends, Discord bots, and games.</strong>
</p>

<p align="center">
  <img src="assets/zpxv-promo.gif" alt="Zpxv Animated Showcase" width="760"/>
</p>

---

## Why Zpxv?

- **Simple, Clean Syntax:** Easy to learn (`let`, `var`, `fn`, `struct`, `impl`, `enum`, `match`, `for i in 0..10`) with zero unnecessary boilerplate.
- **Rust-Level Speed:** No garbage collector. Static type inference and zero-overhead C11 → **LLVM (`clang -O3 -march=native -flto`)** native compilation.
- **Full-Stack & Bare-Metal Ready (`v1.0`):**
  - **OS / Bare-Metal:** `--freestanding`, `--target`, `--emit-obj`, `@packed`, `@export`, `static var`, raw pointers (`*T` / `*mut T`), bitwise ops, `volatile_read`/`volatile_write`, inline `asm("...")`.
  - **Web Backends & APIs:** `std/http.zpx` (HTTP server & HTTPS client), `std/sqlite.zpx` (embedded SQLite), `std/os.zpx`.
  - **Discord Bots:** `std/discord.zpx` (REST API messaging).
  - **Games & Graphics:** `std/gfx.zpx` (`raylib`-powered pixel-art rendering).
- **Project Scaffolding:** `zpxv init <name>` creates a ready-to-run `zpxv.toml` project.

---

## Built with Zpxv

### 1. [WeOS](https://github.com/TunaZpxv/WeOS) — CutefishOS-Inspired Operating System
A modern, bilingual (**English & Turkish**), frosted-glass UEFI graphical operating system written from scratch in **Zpxv (`--freestanding`)**, with bootable **`arm64`** (Apple Silicon / UTM) and **`x86_64`** ISOs available in [WeOS Releases](https://github.com/TunaZpxv/WeOS/releases).

### 2. Penguin Dive (`game/penguin_dive.zpx`)
An underwater pixel-art arcade game written entirely in Zpxv!
<p align="center">
  <img src="assets/penguin-game.png" alt="Zpxv Penguin Dive Game" width="720"/>
</p>

### 3. Web Backend & Discord Bot Examples
- [`examples/web_backend.zpx`](examples/web_backend.zpx) — REST API server backed by SQLite
- [`examples/discord_bot.zpx`](examples/discord_bot.zpx) — Discord REST API bot

---

## Quick Example (`examples/structs.zpx`)

```rust
struct Penguin {
    x: f32,
    y: f32,
}

impl Penguin {
    fn swim(&mut self, dx: f32) {
        self.x += dx
    }
}

fn main() {
    var p = Penguin { x: 10.0, y: 20.0 }
    for step in 0..10 {
        p.swim(6.0)
    }
    print(p.x)
}
```

---

## Benchmarks: Zpxv vs Rust

Measured on Apple Silicon (`arm64`) comparing `zpxv build --release` against `rustc -C opt-level=3 -C target-cpu=native` via `benchmarks/run.sh` (best of 3 runs):

| Benchmark | Description | Zpxv (ms) | Rust (ms) | Ratio | Output |
| :--- | :--- | ---: | ---: | ---: | ---: |
| `sieve` | Sieve of Eratosthenes up to 10,000,000 | **13.40** | 13.69 | **1.02x** | `664579` |
| `mandelbrot` | 1000×1000×200 `f64` fractal loop | **101.91** | 102.17 | **1.00x** | `55919401` |
| `fib` | Recursive `fib(42)` | **455.24** | 417.99 | **0.92x** | `267914296` |

---

## Installation & Quick Start

```bash
git clone https://github.com/TunaZpxv/zpxv.git
cd zpxv/compiler
cargo build --release
./target/release/zpxv run ../examples/hello.zpx
```

## Documentation

- [1. Installation & First Program](docs/01-installation.md)
- [2. Language Guide](docs/02-language-guide.md)
- [3. C FFI & Graphics (`std/gfx`)](docs/03-c-ffi-and-graphics.md)
- [4. Compiler Architecture & Benchmarks](docs/04-architecture-and-benchmarks.md)

## License

[MIT](LICENSE)
