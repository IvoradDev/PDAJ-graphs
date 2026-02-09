# FastTransitNetwork

Graph analysis tool with sequential and parallel implementations of BFS, WCC, and PageRank. Built for the PDAJ course.

## Setup

```bash
cargo build --release

python3 -m venv .venv
.venv/bin/pip install matplotlib
```

## Usage

```bash
# BFS from source node
cargo run --release -- bfs --input data/small.txt --source 0
cargo run --release -- bfs --input data/small.txt --source 0 --parallel --threads 4

# Weakly Connected Components
cargo run --release -- wcc --input data/small.txt
cargo run --release -- wcc --input data/small.txt --parallel --threads 4

# PageRank
cargo run --release -- pagerank --input data/small.txt
cargo run --release -- pagerank --input data/small.txt --parallel --damping 0.85 --iterations 100

# Save output to file
cargo run --release -- bfs --input data/small.txt --source 0 --output results.txt
```

## Tests

```bash
cargo test
```

## Benchmarks

```bash
bash bench.sh
```

This generates test graphs, runs all algorithms with 1/2/4/8 threads, outputs CSV results and plots to `results/`.

To generate a custom graph:

```bash
python3 data/generate.py --nodes 50000 --edges 500000 --output data/custom.txt
```
