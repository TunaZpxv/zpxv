# 4. Derleyici Mimarisi ve Hız

## Derleme Boru Hattı

Zpxv derleyicisi (`compiler/`) Rust ile yazılmıştır ve şu aşamalardan oluşur:

1. **Lexer (`lexer.rs`):** Kaynak kodu satır/sütun konumlu token akışına dönüştürür.
2. **Parser (`parser.rs`):** Recursive-descent ayrıştırıcı ile AST üretir.
3. **Type Checker (`typecheck.rs`):** Statik tip çıkarımı, `let` değişmezlik denetimi ve referans kurallarını doğrular.
4. **Codegen (`codegen.rs`):** Çöp toplayıcısız, yüksek öngörülebilirlikli C11 kodu üretir (`--emit-c` ile incelenebilir).
5. **LLVM Backend (`driver.rs`):** Üretilen kodu `clang -std=c11 -O3 -march=native -flto` ile doğrudan hedef işlemcinin doğal makine koduna derler.

## Neden Rust Kadar Hızlı?

Rust (`rustc`), makine kodu üretimi ve optimizasyon için **LLVM** arka ucunu kullanır. Zpxv de `clang` üzerinden aynı **LLVM optimizasyon motorunu** (`-O3`, LTO, vektörleştirme, fonksiyon içi açma/inlining) kullanır ve çalışma zamanında GC duraklaması veya sanal makine (VM) yükü taşımaz.

## Benchmark Metodolojisi

`benchmarks/run.sh` betiği:
- Zpxv kodlarını `zpxv build --release` ile,
- Rust kodlarını `rustc -C opt-level=3 -C target-cpu=native` ile derler,
- Her ikisinin çıktısının birebir aynı olduğunu doğrular,
- 3 koşunun en iyi çalışma süresini milisaniye cinsinden raporlar.
