#!/usr/bin/env python3
"""Generate random graphs for benchmarking.

Usage:
    python generate.py --nodes 100000 --edges 1000000 --output large.txt
    python generate.py --nodes 10000 --edges 50000 --output medium.txt
"""

import argparse
import random


def generate_graph(num_nodes: int, num_edges: int, seed: int = 42) -> list[tuple[int, int]]:
    random.seed(seed)
    edges = set()
    while len(edges) < num_edges:
        u = random.randint(0, num_nodes - 1)
        v = random.randint(0, num_nodes - 1)
        if u != v:
            edges.add((u, v))
    return sorted(edges)


def main():
    parser = argparse.ArgumentParser(description="Generate random test graphs")
    parser.add_argument("--nodes", type=int, default=10000, help="Number of nodes")
    parser.add_argument("--edges", type=int, default=100000, help="Number of edges")
    parser.add_argument("--seed", type=int, default=42, help="Random seed")
    parser.add_argument("--output", type=str, default="graph.txt", help="Output file")
    args = parser.parse_args()

    print(f"Generating graph: {args.nodes} nodes, {args.edges} edges...")
    edges = generate_graph(args.nodes, args.edges, args.seed)

    with open(args.output, "w") as f:
        f.write(f"# Generated graph: {args.nodes} nodes, {len(edges)} edges (seed={args.seed})\n")
        for u, v in edges:
            f.write(f"{u} {v}\n")

    print(f"Written to {args.output}")


if __name__ == "__main__":
    main()
