#!/usr/bin/env -S python3
"""Visualize benchmark results from FastTransitNetwork.

Usage:
    python visualize.py results/bench_large.csv
    python visualize.py results/bench_small.csv results/bench_medium.csv results/bench_large.csv
    python visualize.py results/bench_large.csv --output plots.png
"""

import argparse
import csv
import sys
from pathlib import Path

import matplotlib.pyplot as plt
import matplotlib.ticker as ticker


def load_csv(path: str) -> list[dict]:
    rows = []
    with open(path) as f:
        reader = csv.DictReader(f)
        for row in reader:
            row["threads"] = int(row["threads"])
            row["elapsed_ms"] = float(row["elapsed_ms"])
            rows.append(row)
    return rows


def plot_single_file(rows: list[dict], title: str, axes_time, axes_speedup):
    """Plot execution time and speedup charts for one benchmark file."""
    algorithms = ["bfs", "wcc", "pagerank"]
    colors = {"bfs": "#2196F3", "wcc": "#4CAF50", "pagerank": "#FF9800"}
    labels = {"bfs": "BFS", "wcc": "WCC", "pagerank": "PageRank"}

    for idx, algo in enumerate(algorithms):
        ax_t = axes_time[idx]
        ax_s = axes_speedup[idx]

        # Sequential baseline
        seq_rows = [r for r in rows if r["algorithm"] == algo and r["variant"] == "sequential"]
        seq_time = seq_rows[0]["elapsed_ms"] if seq_rows else None

        # Parallel results
        par_rows = sorted(
            [r for r in rows if r["algorithm"] == algo and r["variant"] == "parallel"],
            key=lambda r: r["threads"],
        )
        threads = [r["threads"] for r in par_rows]
        times = [r["elapsed_ms"] for r in par_rows]

        color = colors[algo]

        # --- Execution time plot ---
        if seq_time is not None:
            ax_t.axhline(y=seq_time, color=color, linestyle="--", alpha=0.6, label="Sequential")
        ax_t.plot(threads, times, "o-", color=color, linewidth=2, markersize=6, label="Parallel")
        ax_t.set_title(f"{labels[algo]}", fontsize=12, fontweight="bold")
        ax_t.set_xlabel("Threads")
        ax_t.set_ylabel("Time (ms)")
        ax_t.set_xticks(threads)
        ax_t.legend(fontsize=8)
        ax_t.grid(True, alpha=0.3)
        ax_t.set_ylim(bottom=0)

        # --- Speedup plot ---
        if seq_time is not None and threads:
            speedups = [seq_time / t for t in times]
            max_threads = max(threads)
            # Ideal speedup line
            ideal_x = list(range(1, max_threads + 1))
            ideal_y = ideal_x
            ax_s.plot(ideal_x, ideal_y, "k--", alpha=0.3, label="Ideal")
            ax_s.plot(threads, speedups, "o-", color=color, linewidth=2, markersize=6, label="Actual")
            ax_s.set_title(f"{labels[algo]} Speedup", fontsize=12, fontweight="bold")
            ax_s.set_xlabel("Threads")
            ax_s.set_ylabel("Speedup (seq / parallel)")
            ax_s.set_xticks(threads)
            ax_s.legend(fontsize=8)
            ax_s.grid(True, alpha=0.3)
            ax_s.set_ylim(bottom=0)


def visualize_single(csv_path: str, output: str | None):
    """Visualize a single benchmark CSV file."""
    rows = load_csv(csv_path)
    name = Path(csv_path).stem.replace("bench_", "").capitalize()

    fig, axes = plt.subplots(2, 3, figsize=(14, 8))
    fig.suptitle(f"FastTransitNetwork Benchmarks — {name} Graph", fontsize=14, fontweight="bold")

    plot_single_file(rows, name, axes[0], axes[1])

    plt.tight_layout()
    if output:
        plt.savefig(output, dpi=150, bbox_inches="tight")
        print(f"Saved to {output}")
    else:
        plt.show()


def visualize_multi(csv_paths: list[str], output: str | None):
    """Visualize multiple benchmark CSV files side by side (one row per file)."""
    algorithms = ["bfs", "wcc", "pagerank"]
    colors = {"bfs": "#2196F3", "wcc": "#4CAF50", "pagerank": "#FF9800"}
    labels = {"bfs": "BFS", "wcc": "WCC", "pagerank": "PageRank"}

    n_files = len(csv_paths)
    fig, axes = plt.subplots(n_files, 3, figsize=(14, 4 * n_files))
    if n_files == 1:
        axes = [axes]

    fig.suptitle("FastTransitNetwork — Speedup Comparison", fontsize=14, fontweight="bold", y=1.02)

    for row_idx, csv_path in enumerate(csv_paths):
        rows = load_csv(csv_path)
        name = Path(csv_path).stem.replace("bench_", "").capitalize()

        for col_idx, algo in enumerate(algorithms):
            ax = axes[row_idx][col_idx]
            color = colors[algo]

            seq_rows = [r for r in rows if r["algorithm"] == algo and r["variant"] == "sequential"]
            seq_time = seq_rows[0]["elapsed_ms"] if seq_rows else None

            par_rows = sorted(
                [r for r in rows if r["algorithm"] == algo and r["variant"] == "parallel"],
                key=lambda r: r["threads"],
            )
            threads = [r["threads"] for r in par_rows]
            times = [r["elapsed_ms"] for r in par_rows]

            if seq_time and threads:
                speedups = [seq_time / t for t in times]
                max_t = max(threads)
                ax.plot(range(1, max_t + 1), range(1, max_t + 1), "k--", alpha=0.3, label="Ideal")
                ax.plot(threads, speedups, "o-", color=color, linewidth=2, markersize=6, label="Actual")
                ax.set_ylim(bottom=0)

            ax.set_title(f"{labels[algo]} — {name}", fontsize=11, fontweight="bold")
            ax.set_xlabel("Threads")
            if col_idx == 0:
                ax.set_ylabel("Speedup")
            ax.set_xticks(threads)
            ax.legend(fontsize=8)
            ax.grid(True, alpha=0.3)

    plt.tight_layout()
    if output:
        plt.savefig(output, dpi=150, bbox_inches="tight")
        print(f"Saved to {output}")
    else:
        plt.show()


def main():
    parser = argparse.ArgumentParser(description="Visualize FTN benchmark results")
    parser.add_argument("csv_files", nargs="+", help="One or more benchmark CSV files")
    parser.add_argument("--output", "-o", help="Save plot to file instead of showing (e.g. plot.png)")
    args = parser.parse_args()

    if len(args.csv_files) == 1:
        visualize_single(args.csv_files[0], args.output)
    else:
        visualize_multi(args.csv_files, args.output)


if __name__ == "__main__":
    main()
