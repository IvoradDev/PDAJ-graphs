use crate::graph::CsrGraph;
use rayon::prelude::*;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU32, Ordering};

pub fn wcc_sequential(graph: &CsrGraph) -> Vec<u32> {
    let n = graph.num_nodes;
    let mut component = vec![u32::MAX; n];

    for start in 0..n {
        if component[start] != u32::MAX {
            continue;
        }
        let label = start as u32;
        component[start] = label;
        let mut queue = VecDeque::new();
        queue.push_back(start);

        while let Some(u) = queue.pop_front() {
            for &v in graph.sym_neighbors(u) {
                let v = v as usize;
                if component[v] == u32::MAX {
                    component[v] = label;
                    queue.push_back(v);
                }
            }
        }
    }

    component
}

pub fn wcc_parallel(graph: &CsrGraph) -> Vec<u32> {
    let n = graph.num_nodes;
    let parent: Vec<AtomicU32> = (0..n).map(|i| AtomicU32::new(i as u32)).collect();

    (0..n).into_par_iter().for_each(|u| {
        for &v in graph.sym_neighbors(u) {
            union(&parent, u as u32, v);
        }
    });

    let result: Vec<u32> = (0..n)
        .into_par_iter()
        .map(|i| find(&parent, i as u32))
        .collect();

    result
}

fn find(parent: &[AtomicU32], mut x: u32) -> u32 {
    loop {
        let p = parent[x as usize].load(Ordering::Relaxed);
        if p == x {
            return x;
        }
        let gp = parent[p as usize].load(Ordering::Relaxed);
        let _ = parent[x as usize].compare_exchange(p, gp, Ordering::Relaxed, Ordering::Relaxed);
        x = gp;
    }
}

fn union(parent: &[AtomicU32], a: u32, b: u32) {
    let mut ra = find(parent, a);
    let mut rb = find(parent, b);
    while ra != rb {
        if ra > rb {
            std::mem::swap(&mut ra, &mut rb);
        }
        match parent[rb as usize].compare_exchange(rb, ra, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => return,
            Err(_) => {
                ra = find(parent, ra);
                rb = find(parent, rb);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wcc_seq_single_component() {
        let edges = vec![(0, 1), (1, 2), (2, 3)];
        let g = CsrGraph::from_edges(4, &edges).unwrap();
        let comp = wcc_sequential(&g);
        assert!(comp.iter().all(|&c| c == comp[0]));
    }

    #[test]
    fn test_wcc_seq_two_components() {
        let edges = vec![(0, 1), (1, 2), (3, 4)];
        let g = CsrGraph::from_edges(5, &edges).unwrap();
        let comp = wcc_sequential(&g);
        assert_eq!(comp[0], comp[1]);
        assert_eq!(comp[1], comp[2]);
        assert_eq!(comp[3], comp[4]);
        assert_ne!(comp[0], comp[3]);
    }

    #[test]
    fn test_wcc_par_single_component() {
        let edges = vec![(0, 1), (1, 2), (2, 3)];
        let g = CsrGraph::from_edges(4, &edges).unwrap();
        let comp = wcc_parallel(&g);
        assert!(comp.iter().all(|&c| c == comp[0]));
    }

    #[test]
    fn test_wcc_par_two_components() {
        let edges = vec![(0, 1), (1, 2), (3, 4)];
        let g = CsrGraph::from_edges(5, &edges).unwrap();
        let comp = wcc_parallel(&g);
        assert_eq!(comp[0], comp[1]);
        assert_eq!(comp[1], comp[2]);
        assert_eq!(comp[3], comp[4]);
        assert_ne!(comp[0], comp[3]);
    }

    #[test]
    fn test_wcc_seq_par_match() {
        let edges = vec![(0, 1), (2, 3), (4, 5), (1, 3)];
        let g = CsrGraph::from_edges(6, &edges).unwrap();
        let seq = wcc_sequential(&g);
        let par = wcc_parallel(&g);
        for i in 0..6 {
            for j in 0..6 {
                assert_eq!(
                    seq[i] == seq[j],
                    par[i] == par[j],
                    "Mismatch for nodes {} and {}: seq={:?}, par={:?}",
                    i,
                    j,
                    seq,
                    par
                );
            }
        }
    }

    #[test]
    fn test_wcc_isolated_nodes() {
        let g = CsrGraph::from_edges(3, &[]).unwrap();
        let comp = wcc_sequential(&g);
        assert_ne!(comp[0], comp[1]);
        assert_ne!(comp[1], comp[2]);
        assert_ne!(comp[0], comp[2]);
    }
}
