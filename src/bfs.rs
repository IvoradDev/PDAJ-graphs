use crate::graph::CsrGraph;
use rayon::prelude::*;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicI32, Ordering};

pub fn bfs_sequential(graph: &CsrGraph, source: usize) -> Vec<i32> {
    let n = graph.num_nodes;
    let mut dist = vec![-1i32; n];
    dist[source] = 0;

    let mut queue = VecDeque::new();
    queue.push_back(source);

    while let Some(u) = queue.pop_front() {
        let d = dist[u];
        for &v in graph.sym_neighbors(u) {
            let v = v as usize;
            if dist[v] == -1 {
                dist[v] = d + 1;
                queue.push_back(v);
            }
        }
    }

    dist
}

pub fn bfs_parallel(graph: &CsrGraph, source: usize) -> Vec<i32> {
    let n = graph.num_nodes;
    let dist: Vec<AtomicI32> = (0..n).map(|_| AtomicI32::new(-1)).collect();
    dist[source].store(0, Ordering::Relaxed);

    let mut frontier: Vec<usize> = vec![source];

    let mut level = 0i32;
    while !frontier.is_empty() {
        level += 1;
        let next: Vec<usize> = frontier
            .par_iter()
            .flat_map(|&u| {
                let neighbors = graph.sym_neighbors(u);
                neighbors
                    .iter()
                    .filter_map(|&v| {
                        let v = v as usize;
                        if dist[v]
                            .compare_exchange(-1, level, Ordering::Relaxed, Ordering::Relaxed)
                            .is_ok()
                        {
                            Some(v)
                        } else {
                            None
                        }
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        frontier = next;
    }

    dist.into_iter()
        .map(|a| a.into_inner())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chain_graph() -> CsrGraph {
        let edges = vec![(0, 1), (1, 2), (2, 3)];
        CsrGraph::from_edges(4, &edges).unwrap()
    }

    fn disconnected_graph() -> CsrGraph {
        let edges = vec![(0, 1), (1, 2), (3, 4)];
        CsrGraph::from_edges(5, &edges).unwrap()
    }

    #[test]
    fn test_bfs_seq_chain() {
        let g = chain_graph();
        let dist = bfs_sequential(&g, 0);
        assert_eq!(dist, vec![0, 1, 2, 3]);
    }

    #[test]
    fn test_bfs_par_chain() {
        let g = chain_graph();
        let dist = bfs_parallel(&g, 0);
        assert_eq!(dist, vec![0, 1, 2, 3]);
    }

    #[test]
    fn test_bfs_seq_disconnected() {
        let g = disconnected_graph();
        let dist = bfs_sequential(&g, 0);
        assert_eq!(dist[0], 0);
        assert_eq!(dist[1], 1);
        assert_eq!(dist[2], 2);
        assert_eq!(dist[3], -1);
        assert_eq!(dist[4], -1);
    }

    #[test]
    fn test_bfs_par_disconnected() {
        let g = disconnected_graph();
        let dist = bfs_parallel(&g, 0);
        assert_eq!(dist[0], 0);
        assert_eq!(dist[1], 1);
        assert_eq!(dist[2], 2);
        assert_eq!(dist[3], -1);
        assert_eq!(dist[4], -1);
    }

    #[test]
    fn test_bfs_seq_par_match() {
        let edges = vec![(0, 1), (0, 2), (1, 3), (2, 3), (3, 4), (4, 5)];
        let g = CsrGraph::from_edges(6, &edges).unwrap();
        let seq = bfs_sequential(&g, 0);
        let par = bfs_parallel(&g, 0);
        assert_eq!(seq, par);
    }
}
