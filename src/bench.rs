use crate::graph::CsrGraph;
use crate::{bfs, pagerank, wcc};
use std::io::Write;
use std::time::Instant;

pub struct BenchResult {
    pub algorithm: String,
    pub variant: String,
    pub threads: usize,
    pub elapsed_ms: f64,
}

impl BenchResult {
    pub fn csv_header() -> &'static str {
        "algorithm,variant,threads,elapsed_ms"
    }

    pub fn to_csv(&self) -> String {
        format!(
            "{},{},{},{}",
            self.algorithm, self.variant, self.threads, self.elapsed_ms
        )
    }
}

pub fn run_benchmarks(
    graph: &CsrGraph,
    thread_counts: &[usize],
    source: usize,
    damping: f64,
    max_iter: usize,
    tolerance: f64,
) -> Vec<BenchResult> {
    let mut results = Vec::new();

    {
        let start = Instant::now();
        let _ = bfs::bfs_sequential(graph, source);
        let elapsed = start.elapsed().as_secs_f64() * 1000.0;
        eprintln!("BFS sequential: {:.2} ms", elapsed);
        results.push(BenchResult {
            algorithm: "bfs".into(),
            variant: "sequential".into(),
            threads: 1,
            elapsed_ms: elapsed,
        });
    }

    {
        let start = Instant::now();
        let _ = wcc::wcc_sequential(graph);
        let elapsed = start.elapsed().as_secs_f64() * 1000.0;
        eprintln!("WCC sequential: {:.2} ms", elapsed);
        results.push(BenchResult {
            algorithm: "wcc".into(),
            variant: "sequential".into(),
            threads: 1,
            elapsed_ms: elapsed,
        });
    }

    {
        let start = Instant::now();
        let _ = pagerank::pagerank_sequential(graph, damping, max_iter, tolerance);
        let elapsed = start.elapsed().as_secs_f64() * 1000.0;
        eprintln!("PageRank sequential: {:.2} ms", elapsed);
        results.push(BenchResult {
            algorithm: "pagerank".into(),
            variant: "sequential".into(),
            threads: 1,
            elapsed_ms: elapsed,
        });
    }

    for &t in thread_counts {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(t)
            .build()
            .expect("failed to build thread pool");

        pool.install(|| {
            let start = Instant::now();
            let _ = bfs::bfs_parallel(graph, source);
            let elapsed = start.elapsed().as_secs_f64() * 1000.0;
            eprintln!("BFS parallel ({}t): {:.2} ms", t, elapsed);
            results.push(BenchResult {
                algorithm: "bfs".into(),
                variant: "parallel".into(),
                threads: t,
                elapsed_ms: elapsed,
            });
        });

        pool.install(|| {
            let start = Instant::now();
            let _ = wcc::wcc_parallel(graph);
            let elapsed = start.elapsed().as_secs_f64() * 1000.0;
            eprintln!("WCC parallel ({}t): {:.2} ms", t, elapsed);
            results.push(BenchResult {
                algorithm: "wcc".into(),
                variant: "parallel".into(),
                threads: t,
                elapsed_ms: elapsed,
            });
        });

        pool.install(|| {
            let start = Instant::now();
            let _ = pagerank::pagerank_parallel(graph, damping, max_iter, tolerance);
            let elapsed = start.elapsed().as_secs_f64() * 1000.0;
            eprintln!("PageRank parallel ({}t): {:.2} ms", t, elapsed);
            results.push(BenchResult {
                algorithm: "pagerank".into(),
                variant: "parallel".into(),
                threads: t,
                elapsed_ms: elapsed,
            });
        });
    }

    results
}

pub fn write_csv<W: Write>(results: &[BenchResult], mut writer: W) -> std::io::Result<()> {
    writeln!(writer, "{}", BenchResult::csv_header())?;
    for r in results {
        writeln!(writer, "{}", r.to_csv())?;
    }
    Ok(())
}
