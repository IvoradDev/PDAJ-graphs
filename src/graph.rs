use std::fs;
use std::path::Path;

pub struct CsrGraph {
    pub fwd_offsets: Vec<usize>,
    pub fwd_targets: Vec<u32>,
    pub sym_offsets: Vec<usize>,
    pub sym_targets: Vec<u32>,
    pub out_degree: Vec<u32>,
    pub num_nodes: usize,
}

impl CsrGraph {
    pub fn sym_neighbors(&self, u: usize) -> &[u32] {
        &self.sym_targets[self.sym_offsets[u]..self.sym_offsets[u + 1]]
    }

    pub fn fwd_neighbors(&self, u: usize) -> &[u32] {
        &self.fwd_targets[self.fwd_offsets[u]..self.fwd_offsets[u + 1]]
    }

    pub fn from_edge_list_file<P: AsRef<Path>>(path: P) -> std::io::Result<Self> {
        let content = fs::read_to_string(path)?;
        let mut edges: Vec<(u32, u32)> = Vec::new();
        let mut max_id: u32 = 0;

        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with('%') {
                continue;
            }
            let mut parts = line.split_whitespace();
            let src: u32 = parts
                .next()
                .and_then(|s| s.parse().ok())
                .expect("invalid src node");
            let dst: u32 = parts
                .next()
                .and_then(|s| s.parse().ok())
                .expect("invalid dst node");
            if src > max_id {
                max_id = src;
            }
            if dst > max_id {
                max_id = dst;
            }
            edges.push((src, dst));
        }

        let num_nodes = max_id as usize + 1;
        Self::from_edges(num_nodes, &edges)
    }

    pub fn from_edges(num_nodes: usize, edges: &[(u32, u32)]) -> std::io::Result<Self> {
        let (fwd_offsets, fwd_targets) = Self::build_csr(num_nodes, edges);

        let mut sym_edges: Vec<(u32, u32)> = Vec::with_capacity(edges.len() * 2);
        for &(s, d) in edges {
            sym_edges.push((s, d));
            sym_edges.push((d, s));
        }
        sym_edges.sort_unstable();
        sym_edges.dedup();
        let (sym_offsets, sym_targets) = Self::build_csr(num_nodes, &sym_edges);

        let mut out_degree = vec![0u32; num_nodes];
        for &(s, _) in edges {
            out_degree[s as usize] += 1;
        }

        Ok(CsrGraph {
            fwd_offsets,
            fwd_targets,
            sym_offsets,
            sym_targets,
            out_degree,
            num_nodes,
        })
    }

    fn build_csr(num_nodes: usize, edges: &[(u32, u32)]) -> (Vec<usize>, Vec<u32>) {
        let mut sorted = edges.to_vec();
        sorted.sort_unstable();
        sorted.dedup();

        let mut offsets = vec![0usize; num_nodes + 1];
        for &(s, _) in &sorted {
            offsets[s as usize + 1] += 1;
        }
        for i in 1..=num_nodes {
            offsets[i] += offsets[i - 1];
        }

        let targets: Vec<u32> = sorted.iter().map(|&(_, d)| d).collect();
        (offsets, targets)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_graph() {
        let edges = vec![(0, 1), (1, 2), (2, 3)];
        let g = CsrGraph::from_edges(4, &edges).unwrap();

        assert_eq!(g.num_nodes, 4);
        assert_eq!(g.fwd_neighbors(0), &[1]);
        assert_eq!(g.fwd_neighbors(1), &[2]);
        assert_eq!(g.fwd_neighbors(2), &[3]);
        assert_eq!(g.fwd_neighbors(3), &[] as &[u32]);

        assert_eq!(g.sym_neighbors(0), &[1]);
        assert_eq!(g.sym_neighbors(1), &[0, 2]);
        assert_eq!(g.sym_neighbors(2), &[1, 3]);
        assert_eq!(g.sym_neighbors(3), &[2]);
    }

    #[test]
    fn test_out_degree() {
        let edges = vec![(0, 1), (0, 2), (1, 2)];
        let g = CsrGraph::from_edges(3, &edges).unwrap();
        assert_eq!(g.out_degree[0], 2);
        assert_eq!(g.out_degree[1], 1);
        assert_eq!(g.out_degree[2], 0);
    }

    #[test]
    fn test_self_loop() {
        let edges = vec![(0, 0), (0, 1)];
        let g = CsrGraph::from_edges(2, &edges).unwrap();
        assert_eq!(g.fwd_neighbors(0), &[0, 1]);
        assert!(g.sym_neighbors(0).contains(&0));
        assert!(g.sym_neighbors(0).contains(&1));
        assert_eq!(g.sym_neighbors(1), &[0]);
    }
}
