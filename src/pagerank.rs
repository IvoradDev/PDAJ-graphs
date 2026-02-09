use crate::graph::CsrGraph;
use rayon::prelude::*;

pub fn pagerank_sequential(
    graph: &CsrGraph,
    damping: f64,
    max_iter: usize,
    tolerance: f64,
) -> Vec<f64> {
    let n = graph.num_nodes;
    let inv_n = 1.0 / n as f64;
    let mut rank = vec![inv_n; n];
    let mut new_rank = vec![0.0f64; n];

    let dangling: Vec<usize> = (0..n).filter(|&i| graph.out_degree[i] == 0).collect();

    let mut incoming: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n];
    for u in 0..n {
        let deg = graph.out_degree[u] as f64;
        if deg > 0.0 {
            for &v in graph.fwd_neighbors(u) {
                incoming[v as usize].push((u, deg));
            }
        }
    }

    for _iter in 0..max_iter {
        let dangling_sum: f64 = dangling.iter().map(|&d| rank[d]).sum();

        let base = (1.0 - damping) * inv_n + damping * dangling_sum * inv_n;

        for v in 0..n {
            let mut sum = 0.0;
            for &(u, deg) in &incoming[v] {
                sum += rank[u] / deg;
            }
            new_rank[v] = base + damping * sum;
        }

        let diff: f64 = (0..n).map(|i| (new_rank[i] - rank[i]).abs()).sum();

        std::mem::swap(&mut rank, &mut new_rank);

        if diff < tolerance {
            break;
        }
    }

    rank
}

pub fn pagerank_parallel(
    graph: &CsrGraph,
    damping: f64,
    max_iter: usize,
    tolerance: f64,
) -> Vec<f64> {
    let n = graph.num_nodes;
    let inv_n = 1.0 / n as f64;
    let mut rank = vec![inv_n; n];

    let dangling: Vec<usize> = (0..n).filter(|&i| graph.out_degree[i] == 0).collect();

    let mut incoming: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n];
    for u in 0..n {
        let deg = graph.out_degree[u] as f64;
        if deg > 0.0 {
            for &v in graph.fwd_neighbors(u) {
                incoming[v as usize].push((u, deg));
            }
        }
    }

    for _iter in 0..max_iter {
        let dangling_sum: f64 = dangling.par_iter().map(|&d| rank[d]).sum();

        let base = (1.0 - damping) * inv_n + damping * dangling_sum * inv_n;

        let new_rank: Vec<f64> = incoming
            .par_iter()
            .map(|inc| {
                let mut sum = 0.0;
                for &(u, deg) in inc {
                    sum += rank[u] / deg;
                }
                base + damping * sum
            })
            .collect();

        let diff: f64 = rank
            .par_iter()
            .zip(new_rank.par_iter())
            .map(|(old, new)| (new - old).abs())
            .sum();

        rank = new_rank;

        if diff < tolerance {
            break;
        }
    }

    rank
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pagerank_seq_sum_to_one() {
        let edges = vec![(0, 1), (1, 2), (2, 0), (2, 3)];
        let g = CsrGraph::from_edges(4, &edges).unwrap();
        let pr = pagerank_sequential(&g, 0.85, 100, 1e-6);
        let sum: f64 = pr.iter().sum();
        assert!((sum - 1.0).abs() < 1e-4, "PageRank sum = {}", sum);
    }

    #[test]
    fn test_pagerank_par_sum_to_one() {
        let edges = vec![(0, 1), (1, 2), (2, 0), (2, 3)];
        let g = CsrGraph::from_edges(4, &edges).unwrap();
        let pr = pagerank_parallel(&g, 0.85, 100, 1e-6);
        let sum: f64 = pr.iter().sum();
        assert!((sum - 1.0).abs() < 1e-4, "PageRank sum = {}", sum);
    }

    #[test]
    fn test_pagerank_seq_par_close() {
        let edges = vec![
            (0, 1),
            (1, 2),
            (2, 0),
            (2, 3),
            (3, 1),
            (0, 3),
        ];
        let g = CsrGraph::from_edges(4, &edges).unwrap();
        let seq = pagerank_sequential(&g, 0.85, 100, 1e-10);
        let par = pagerank_parallel(&g, 0.85, 100, 1e-10);
        for i in 0..4 {
            assert!(
                (seq[i] - par[i]).abs() < 1e-10,
                "Node {}: seq={}, par={}",
                i,
                seq[i],
                par[i]
            );
        }
    }

    #[test]
    fn test_pagerank_star_graph() {
        let edges = vec![(1, 0), (2, 0), (3, 0)];
        let g = CsrGraph::from_edges(4, &edges).unwrap();
        let pr = pagerank_sequential(&g, 0.85, 100, 1e-6);
        assert!(pr[0] > pr[1]);
        assert!(pr[0] > pr[2]);
        assert!(pr[0] > pr[3]);
    }

    #[test]
    fn test_pagerank_all_dangling() {
        let g = CsrGraph::from_edges(3, &[]).unwrap();
        let pr = pagerank_sequential(&g, 0.85, 100, 1e-6);
        let expected = 1.0 / 3.0;
        for &r in &pr {
            assert!((r - expected).abs() < 1e-6);
        }
    }
}
