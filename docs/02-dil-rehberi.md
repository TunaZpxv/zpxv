# 2. Dil Rehberi (Sıfırdan Zpxv)

Zpxv kuralları basit, öğrenmesi hızlı ve hataları derleme zamanında yakalayan statik tipli bir dildir.

## 1. Değişkenler ve Sabitler

- **`let`** değişmez (immutable) değişken tanımlar.
- **`var`** değişebilir (mutable) değişken tanımlar.
- **`const`** derleme zamanı sabiti tanımlar (dizi boyutlarında da kullanılabilir).

```rust
const MAX_PUAN: i32 = 100

fn main() {
    let isim = "Penguen"      // str (tip otomatik çıkarılır)
    var skor: i32 = 0         // açık tip belirtimi
    skor += 10
    print(isim)
    print(skor)
}
```

## 2. Temel Tipler

| Tip | Açıklama |
| :--- | :--- |
| `i32`, `i64` | 32-bit ve 64-bit işaretli tam sayı |
| `u8` | 8-bit işaretsiz bayt |
| `f32`, `f64` | 32-bit ve 64-bit ondalıklı sayı |
| `bool` | `true` veya `false` |
| `str` | Metin sabiti |
| `void` | Dönüş değeri olmayan fonksiyonlar |

Tip dönüşümleri `as` ile açıkça yapılır:
```rust
let a: i32 = 5
let b: f32 = (a as f32) * 2.5
```

## 3. Kontrol Akışı

Parantez zorunlu değildir:

```rust
if skor > 50 {
    print("Harika!")
} else if skor > 20 {
    print("Iyi!")
} else {
    print("Devam et!")
}

var sayac = 0
while sayac < 3 {
    print(sayac)
    sayac += 1
}

for i in 0..5 {
    print(i) // 0, 1, 2, 3, 4
}
```

`break` ve `continue` tüm döngülerde desteklenir.

## 4. Fonksiyonlar ve Referanslar (`&` / `&mut`)

```rust
fn topla(a: i32, b: i32) -> i32 {
    return a + b
}

fn artir(x: &mut i32) {
    *x // not: struct alanları ve dizi elemanları doğrudan p.x / arr[i] ile güncellenir
}
```

Struct ve dizileri `&mut` ile fonksiyona geçirirken okuma/yazma doğrudan `.` ve `[]` ile yapılır:

```rust
struct Oyuncu {
    can: i32,
}

fn hasar_al(o: &mut Oyuncu, miktar: i32) {
    o.can -= miktar
}
```

## 5. Sabit Boyutlu Diziler

```rust
var sayilar: [i32; 4] = [10, 20, 30, 40]
var sifirlar: [u8; 1000] = [0; 1000]
sayilar[2] = 99
```

## 6. Modül Dahil Etme (`import`)

```rust
import "std/math.zpx"
import "std/gfx.zpx"
```
