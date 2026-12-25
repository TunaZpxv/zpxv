# 2. Language Guide

Zpxv has a small, clean syntax that is easy to learn while enforcing static types at compile time.

## 1. Variables & Constants

- **`let`** declares an immutable binding.
- **`var`** declares a mutable binding.
- **`const`** declares a compile-time constant (usable in fixed array sizes).

```rust
const MAX_SCORE: i32 = 100

fn main() {
    let name = "Penguin"      // str (type inferred)
    var score: i32 = 0        // explicit type
    score += 10
    print(name)
    print(score)
}
```

## 2. Primitive Types

| Type | Description |
| :--- | :--- |
| `i32`, `i64` | 32-bit and 64-bit signed integers |
| `u8` | 8-bit unsigned byte |
| `f32`, `f64` | 32-bit and 64-bit floating-point numbers |
| `bool` | `true` or `false` |
| `str` | String literal |
| `void` | Functions with no return value |

Explicit casts use `as`:
```rust
let a: i32 = 5
let b: f32 = (a as f32) * 2.5
```

## 3. Control Flow

Parentheses around conditions are not required:

```rust
if score > 50 {
    print("Awesome!")
} else if score > 20 {
    print("Nice!")
} else {
    print("Keep going!")
}

var count = 0
while count < 3 {
    print(count)
    count += 1
}

for i in 0..5 {
    print(i) // 0, 1, 2, 3, 4
}
```

`break` and `continue` work in both `while` and `for` loops.

## 4. Structs, Functions & References (`&` / `&mut`)

```rust
struct Penguin {
    x: f32,
    y: f32,
}

fn swim(p: &mut Penguin, dx: f32) {
    p.x += dx
}
```

Field and array indexing on `&T` / `&mut T` automatically dereference (`p.x`, `arr[i]`).

## 5. Fixed-Size Arrays

```rust
var nums: [i32; 4] = [10, 20, 30, 40]
var zeros: [u8; 1000] = [0; 1000]
nums[2] = 99
```

## 6. Imports

```rust
import "std/math.zpx"
import "std/gfx.zpx"
```
