# 3. C FFI ve Grafik (`std/gfx`)

Zpxv, doğrudan C ABI ile uyumlu olduğu için harici C fonksiyonlarını `extern fn` ile bildirip sıfır ek maliyetle çağırabilirsiniz.

## `extern fn` Kullanımı

```rust
extern fn sin(x: f64) -> f64
extern fn sqrt(x: f64) -> f64

fn main() {
    print(sqrt(144.0))
}
```

## `std/gfx.zpx` ile Piksel-Art Oyun Geliştirme

`std/gfx.zpx` içe aktarıldığında derleyici otomatik olarak `runtime/zpxv_gfx.c` ve `raylib` kütüphanesini bağlar (`320×180` sanal piksel-art çözünürlüğü, 60 FPS).

```rust
import "std/gfx.zpx"

fn main() {
    gfx_init(960, 540, "Merhaba Piksel")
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

Derleme:
```bash
zpxv run oyun.zpx --release --gfx
```
