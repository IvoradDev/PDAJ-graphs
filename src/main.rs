// Student: Ivan Radmilovic E2-49-2025, PDAJ 

mod bench;
mod bfs;
mod graph;
mod pagerank;
mod wcc;

use clap::{Parser, Subcommand};
use graph::CsrGraph;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::time::Instant;

#[derive(Parser)]
#[command(name = "ftn", about = "FastTransitNetwork - Graph analysis tool")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Bfs {
        #[arg(short, long)]
        input: String,
        #[arg(short, long)]
        source: usize,
        #[arg(short, long, default_value_t = false)]
        parallel: bool,
        #[arg(short, long)]
        threads: Option<usize>,
        #[arg(short, long)]
        output: Option<String>,
    },
    Wcc {
        #[arg(short, long)]
        input: String,
        #[arg(short, long, default_value_t = false)]
        parallel: bool,
        #[arg(short, long)]
        threads: Option<usize>,
        #[arg(short, long)]
        output: Option<String>,
    },
    Pagerank {
        #[arg(short, long)]
        input: String,
        #[arg(short, long, default_value_t = false)]
        parallel: bool,
        #[arg(short, long)]
        threads: Option<usize>,
        #[arg(short, long, default_value_t = 0.85)]
        damping: f64,
        #[arg(long, default_value_t = 100)]
        iterations: usize,
        #[arg(short, long)]
        output: Option<String>,
    },
    Bench {
        #[arg(short, long)]
        input: String,
        #[arg(short, long, default_value = "1,2,4,8")]
        threads: String,
        #[arg(short, long)]
        output: Option<String>,
    },
}

fn configure_threads(threads: Option<usize>) {
    if let Some(t) = threads {
        rayon::ThreadPoolBuilder::new()
            .num_threads(t)
            .build_global()
            .ok();
    }
}

fn get_writer(output: &Option<String>) -> io::Result<Box<dyn Write>> {
    match output {
        Some(path) => Ok(Box::new(BufWriter::new(File::create(path)?))),
        None => Ok(Box::new(BufWriter::new(io::stdout().lock()))),
    }
}

fn main() -> io::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Bfs {
            input,
            source,
            parallel,
            threads,
            output,
        } => {
            let graph = CsrGraph::from_edge_list_file(&input)?;
            eprintln!(
                "Loaded graph: {} nodes, {} directed edges",
                graph.num_nodes,
                graph.fwd_targets.len()
            );

            if source >= graph.num_nodes {
                eprintln!("Error: source node {} out of range (0..{})", source, graph.num_nodes);
                std::process::exit(1);
            }

            configure_threads(threads);

            let start = Instant::now();
            let dist = if parallel {
                bfs::bfs_parallel(&graph, source)
            } else {
                bfs::bfs_sequential(&graph, source)
            };
            let elapsed = start.elapsed();
            eprintln!(
                "BFS ({}) from node {}: {:.2} ms",
                if parallel { "parallel" } else { "sequential" },
                source,
                elapsed.as_secs_f64() * 1000.0
            );

            let mut writer = get_writer(&output)?;
            for (node, d) in dist.iter().enumerate() {
                writeln!(writer, "{} {}", node, d)?;
            }
        }

        Commands::Wcc {
            input,
            parallel,
            threads,
            output,
        } => {
            let graph = CsrGraph::from_edge_list_file(&input)?;
            eprintln!(
                "Loaded graph: {} nodes, {} directed edges",
                graph.num_nodes,
                graph.fwd_targets.len()
            );

            configure_threads(threads);

            let start = Instant::now();
            let comp = if parallel {
                wcc::wcc_parallel(&graph)
            } else {
                wcc::wcc_sequential(&graph)
            };
            let elapsed = start.elapsed();
            eprintln!(
                "WCC ({}): {:.2} ms",
                if parallel { "parallel" } else { "sequential" },
                elapsed.as_secs_f64() * 1000.0
            );

            let num_components = {
                let mut ids: Vec<u32> = comp.clone();
                ids.sort_unstable();
                ids.dedup();
                ids.len()
            };
            eprintln!("Found {} components", num_components);

            let mut writer = get_writer(&output)?;
            for (node, c) in comp.iter().enumerate() {
                writeln!(writer, "{} {}", node, c)?;
            }
        }

        Commands::Pagerank {
            input,
            parallel,
            threads,
            damping,
            iterations,
            output,
        } => {
            let graph = CsrGraph::from_edge_list_file(&input)?;
            eprintln!(
                "Loaded graph: {} nodes, {} directed edges",
                graph.num_nodes,
                graph.fwd_targets.len()
            );

            configure_threads(threads);

            let start = Instant::now();
            let rank = if parallel {
                pagerank::pagerank_parallel(&graph, damping, iterations, 1e-6)
            } else {
                pagerank::pagerank_sequential(&graph, damping, iterations, 1e-6)
            };
            let elapsed = start.elapsed();
            eprintln!(
                "PageRank ({}): {:.2} ms",
                if parallel { "parallel" } else { "sequential" },
                elapsed.as_secs_f64() * 1000.0
            );

            let sum: f64 = rank.iter().sum();
            eprintln!("Rank sum: {:.6}", sum);

            let mut writer = get_writer(&output)?;
            for (node, r) in rank.iter().enumerate() {
                writeln!(writer, "{} {:.10}", node, r)?;
            }
        }

        Commands::Bench {
            input,
            threads,
            output,
        } => {
            let graph = CsrGraph::from_edge_list_file(&input)?;
            eprintln!(
                "Loaded graph: {} nodes, {} directed edges",
                graph.num_nodes,
                graph.fwd_targets.len()
            );

            let thread_counts: Vec<usize> = threads
                .split(',')
                .map(|s| s.trim().parse::<usize>().expect("invalid thread count"))
                .collect();

            let results = bench::run_benchmarks(&graph, &thread_counts, 0, 0.85, 100, 1e-6);

            let writer = get_writer(&output)?;
            bench::write_csv(&results, writer)?;
        }
    }

    Ok(())
}
