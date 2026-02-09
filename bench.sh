#!/usr/bin/env bash
# Performance benchmark script for FastTransitNetwork
# Generates test graphs and runs benchmarks with varying thread counts

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
DATA_DIR="$SCRIPT_DIR/data"
RESULTS_DIR="$SCRIPT_DIR/results"

mkdir -p "$DATA_DIR" "$RESULTS_DIR"

# Build in release mode
echo "=== Building release binary ==="
cargo build --release --manifest-path="$SCRIPT_DIR/Cargo.toml"
BIN="$SCRIPT_DIR/target/release/ftn"

# Generate test graphs if they don't exist
if [ ! -f "$DATA_DIR/medium.txt" ]; then
    echo "=== Generating medium graph (10K nodes, 100K edges) ==="
    python3 "$DATA_DIR/generate.py" --nodes 10000 --edges 100000 --output "$DATA_DIR/medium.txt"
fi

if [ ! -f "$DATA_DIR/large.txt" ]; then
    echo "=== Generating large graph (100K nodes, 1M edges) ==="
    python3 "$DATA_DIR/generate.py" --nodes 100000 --edges 1000000 --output "$DATA_DIR/large.txt"
fi

THREAD_COUNTS="1,2,4,8"

echo ""
echo "=== Running benchmarks on small graph ==="
"$BIN" bench --input "$DATA_DIR/small.txt" --threads "$THREAD_COUNTS" --output "$RESULTS_DIR/bench_small.csv"
echo "Results written to $RESULTS_DIR/bench_small.csv"

echo ""
echo "=== Running benchmarks on medium graph ==="
"$BIN" bench --input "$DATA_DIR/medium.txt" --threads "$THREAD_COUNTS" --output "$RESULTS_DIR/bench_medium.csv"
echo "Results written to $RESULTS_DIR/bench_medium.csv"

echo ""
echo "=== Running benchmarks on large graph ==="
"$BIN" bench --input "$DATA_DIR/large.txt" --threads "$THREAD_COUNTS" --output "$RESULTS_DIR/bench_large.csv"
echo "Results written to $RESULTS_DIR/bench_large.csv"

echo ""
echo "=== All benchmarks complete ==="
echo "CSV results in $RESULTS_DIR/"

# Print summary
echo ""
echo "=== Summary (large graph) ==="
column -t -s',' "$RESULTS_DIR/bench_large.csv" 2>/dev/null || cat "$RESULTS_DIR/bench_large.csv"

# Generate plots
VENV_PYTHON="$SCRIPT_DIR/.venv/bin/python"
VISUALIZE="$SCRIPT_DIR/visualize.py"

if [ -f "$VENV_PYTHON" ] && [ -f "$VISUALIZE" ]; then
    echo ""
    echo "=== Generating plots ==="
    "$VENV_PYTHON" "$VISUALIZE" "$RESULTS_DIR/bench_large.csv" --output "$RESULTS_DIR/plot_large.png"
    "$VENV_PYTHON" "$VISUALIZE" "$RESULTS_DIR/bench_small.csv" "$RESULTS_DIR/bench_medium.csv" "$RESULTS_DIR/bench_large.csv" --output "$RESULTS_DIR/plot_all.png"
    echo "Plots saved to $RESULTS_DIR/"
else
    echo ""
    echo "=== Skipping plots (no venv found) ==="
    echo "To enable plots: python3 -m venv .venv && .venv/bin/pip install matplotlib"
fi
