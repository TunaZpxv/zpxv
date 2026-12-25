<p align="center">
  <img src="assets/zpxv-logo.svg" alt="Zpxv Penguen Maskot ve Logo" width="460"/>
</p>

<h1 align="center">Zpxv (<code>.zpx</code>)</h1>

<p align="center">
  <strong>Öğrenmesi kolay, kuralları basit, Rust hızında çalışan penguen güçlü programlama dili.</strong>
</p>

---

## Neden Zpxv?

- **Basit ve Okunabilir Kurallar:** Python kadar sade sözdizimi (`let`, `var`, `fn`, `struct`, `for i in 0..10`), gereksiz parantez veya noktalı virgül zorunluluğu yok.
- **Rust Seviyesinde Hız:** Çöp toplayıcı (GC) yok. Statik tip çıkarımı ve sıfır ek yüklü C11 → **LLVM (`clang -O3 -march=native -flto`)** derleme hattı ile doğrudan doğal makine koduna derlenir.
- **Doğrudan C FFI (`extern fn`):** C kütüphanelerine (ör. `raylib`) ek bağlayıcı katmanı olmadan sıfır maliyetle bağlanır.
- **Penguen Güçlü Oyun Ekosistemi:** Dahili `std/gfx.zpx` katmanı ile piksel-art oyunlar tek komutla derlenir.

---

## Hızlı Örnek (`examples/structs.zpx`)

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

## Kurulum ve Çalıştırma

### Gereksinimler
- **Rust** (`cargo`, `rustc`) — derleyiciyi derlemek için
- **Clang** (LLVM) — native makine kodu üretimi için
- **Raylib** (yalnızca grafik/oyun için): `brew install raylib` (macOS)

### Derleyiciyi Derle
```bash
git clone https://github.com/TunaZpxv/zpxv.git
cd zpxv/compiler
cargo build --release
```

### İlk `.zpx` Programını Çalıştır
```bash
./compiler/target/release/zpxv run examples/hello.zpx
```

---

## Hız Karşılaştırması: Zpxv vs Rust

Apple Silicon (`arm64`) üzerinde `zpxv build --release` ve `rustc -C opt-level=3 -C target-cpu=native` ile `benchmarks/run.sh` kullanılarak ölçülen gerçek sonuçlar (3 koşunun en iyisi):

| Benchmark | Açıklama | Zpxv (ms) | Rust (ms) | Hız Oranı | Çıktı |
| :--- | :--- | ---: | ---: | ---: | ---: |
| `sieve` | 10.000.000'a kadar Eratosthenes asal eleği | **13.40** | 13.69 | **1.02x** | `664579` |
| `mandelbrot` | 1000×1000×200 `f64` fraktal döngüsü | **101.91** | 102.17 | **1.00x** | `55919401` |
| `fib` | Özyinelemeli `fib(42)` | **455.24** | 417.99 | **0.92x** | `267914296` |

Kendiniz doğrulamak için:
```bash
./benchmarks/run.sh
```

---

## Zpxv ile Yapılan Oyun: Penguen Dalışı (`game/penguin_dive.zpx`)

Tamamen **Zpxv (`.zpx`)** ile yazılmış, piksel-art su altı penguen oyunu!

<p align="center">
  <img src="assets/penguin-game.png" alt="Zpxv Penguen Dalışı Oyunu" width="720"/>
</p>

### Oyunu Çalıştır
```bash
./compiler/target/release/zpxv run game/penguin_dive.zpx --release --gfx
```
- **Kontroller:** `WASD` / `Ok Tuşları` (veya fare sol tık) ile yüz, `Space` / `Shift` ile su altı **Dash** at!
- **Amaç:** Süre dolmadan turkuaz ve nadir altın balıkları yakala, kombo yap.

---

## Dokümantasyon

- [1. Kurulum ve İlk Program](docs/01-kurulum.md)
- [2. Dil Rehberi (Sıfırdan Zpxv)](docs/02-dil-rehberi.md)
- [3. C FFI ve Grafik (`std/gfx`)](docs/03-c-ffi-ve-grafik.md)
- [4. Derleyici Mimarisi ve Hız](docs/04-mimari-ve-hiz.md)

---

## Lisans

[MIT](LICENSE)
