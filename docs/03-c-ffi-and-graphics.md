# 3. C FFI & Graphics (`std/gfx`)

Zpxv is directly C-ABI compatible, allowing you to declare external C functions with `extern fn` and call them with zero overhead.

## Using `extern fn`

```rust
extern fn sin(x: f64) -> f64
extern fn sqrt(x: f64) -> f64

fn main() {
    print(sqrt(144.0))
}
```

## Pixel-Art Games with `std/gfx.zpx`

Importing `std/gfx.zpx` automatically links `runtime/zpxv_gfx.c` and `raylib`, providing a crisp `320×180` virtual pixel-art canvas scaled to a `960×540` window at 60 FPS.

```rust
import "std/gfx.zpx"

fn main() {
    gfx_init(960, 540, "Hello Pixel")
    while !gfx_should_close() {
        gfx_begin()
        gfx_clear(15, 30, 90)
        gfx_rect(150, 80, 20, 20, 94, 234, 212, 255)
        gfx_text("Zpxv!", 136, 50, 12, 255, 255, 255, 255)
        gfx_end()
    }
    gfx_close()
}
```

Build & run:
```bash
zpxv run game.zpx --release --gfx
```
