# 1. Kurulum ve İlk Program

Zpxv (`.zpx`), kurulumu hafif ve bağımlılıkları az olacak şekilde tasarlanmıştır.

## Gereksinimler

1. **Rust Toolchain** (`rustc` ve `cargo`)
2. **Clang** (macOS'ta Xcode Command Line Tools ile gelir, Linux'ta `clang` paketi)
3. **Raylib** *(sadece grafik/oyun geliştirme için)*:
   - macOS: `brew install raylib pkg-config`
   - Ubuntu/Debian: `sudo apt install libraylib-dev pkg-config`

## Derleyiciyi Derleme

```bash
cd zpxv/compiler
cargo build --release
```

Üretilen ikili dosya: `compiler/target/release/zpxv`. İsterseniz PATH'e ekleyebilirsiniz:

```bash
export PATH="$PWD/compiler/target/release:$PATH"
```

## CLI Komutları

- `zpxv run <dosya.zpx>`: Derler ve anında çalıştırır.
- `zpxv build <dosya.zpx> [-o cikti] [--release] [--emit-c] [--gfx]`: Doğal ikili (native binary) üretir.
- `zpxv check <dosya.zpx>`: Yalnızca sözdizimi ve tip kontrolü yapar.
- `zpxv version`: Derleyici sürümünü gösterir.

## İlk Program: `merhaba.zpx`

```rust
fn main() {
    print("Merhaba, Zpxv!")
}
```

Çalıştırma:
```bash
zpxv run merhaba.zpx
```
