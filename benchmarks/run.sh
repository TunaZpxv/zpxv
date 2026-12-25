#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ZPXV="$ROOT/compiler/target/release/zpxv"
BIN_DIR="$ROOT/benchmarks/bin"
mkdir -p "$BIN_DIR"

if [ ! -x "$ZPXV" ]; then
    echo "Building zpxv compiler in release mode..."
    (cd "$ROOT/compiler" && cargo build --release)
fi

measure_ms() {
    local cmd="$1"
    python3 -c "
import subprocess, time
best = 1e9
out = ''
for _ in range(3):
    t0 = time.perf_counter()
    res = subprocess.run(['$cmd'], capture_output=True, text=True, check=True)
    dt = (time.perf_counter() - t0) * 1000.0
    out = res.stdout.strip()
    if dt < best:
        best = dt
print(f'{best:.2f}|{out}')
"
}

printf "%-14s | %-12s | %-12s | %-10s | %s\n" "Benchmark" "Zpxv (ms)" "Rust (ms)" "Ratio" "Output"
printf -- "---------------|--------------|--------------|------------|----------\n"

for name in sieve mandelbrot fib; do
    "$ZPXV" build "$ROOT/benchmarks/${name}.zpx" -o "$BIN_DIR/${name}_zpxv" --release >/dev/null
    rustc -C opt-level=3 -C target-cpu=native "$ROOT/benchmarks/${name}.rs" -o "$BIN_DIR/${name}_rust"

    z_res=$(measure_ms "$BIN_DIR/${name}_zpxv")
    r_res=$(measure_ms "$BIN_DIR/${name}_rust")

    z_ms="${z_res%%|*}"
    z_out="${z_res##*|}"
    r_ms="${r_res%%|*}"
    r_out="${r_res##*|}"

    if [ "$z_out" != "$r_out" ]; then
        echo "MISMATCH on $name: Zpxv='$z_out' vs Rust='$r_out'"
        exit 1
    fi

    ratio=$(python3 -c "print(f'{float(\"$r_ms\") / float(\"$z_ms\"):.2f}x')")
    printf "%-14s | %-12s | %-12s | %-10s | %s\n" "$name" "$z_ms" "$r_ms" "$ratio" "$z_out"
done
