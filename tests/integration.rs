use std::io::Write;
use std::process::Command;
use tempfile::NamedTempFile;

fn ftn_binary() -> String {
    let output = Command::new("cargo")
        .args(["build", "--quiet"])
        .output()
        .expect("failed to build");
    assert!(output.status.success(), "cargo build failed");

    let mut path = std::env::current_dir().unwrap();
    path.push("target");
    path.push("debug");
    path.push("ftn");
    path.to_string_lossy().to_string()
}

fn write_temp_graph(edges: &[(u32, u32)]) -> NamedTempFile {
    let mut f = NamedTempFile::new().unwrap();
    writeln!(f, "# test graph").unwrap();
    for &(s, d) in edges {
        writeln!(f, "{} {}", s, d).unwrap();
    }
    f.flush().unwrap();
    f
}

#[test]
fn test_bfs_sequential_cli() {
    let bin = ftn_binary();
    let graph = write_temp_graph(&[(0, 1), (1, 2), (2, 3)]);

    let output = Command::new(&bin)
        .args(["bfs", "--input", graph.path().to_str().unwrap(), "--source", "0"])
        .output()
        .expect("failed to run");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let lines: Vec<&str> = stdout.trim().lines().collect();
    assert_eq!(lines.len(), 4);
    assert_eq!(lines[0], "0 0");
    assert_eq!(lines[1], "1 1");
    assert_eq!(lines[2], "2 2");
    assert_eq!(lines[3], "3 3");
}

#[test]
fn test_bfs_parallel_cli() {
    let bin = ftn_binary();
    let graph = write_temp_graph(&[(0, 1), (1, 2), (2, 3)]);

    let output = Command::new(&bin)
        .args([
            "bfs",
            "--input",
            graph.path().to_str().unwrap(),
            "--source",
            "0",
            "--parallel",
        ])
        .output()
        .expect("failed to run");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let lines: Vec<&str> = stdout.trim().lines().collect();
    assert_eq!(lines[0], "0 0");
    assert_eq!(lines[3], "3 3");
}

#[test]
fn test_wcc_sequential_cli() {
    let bin = ftn_binary();
    let graph = write_temp_graph(&[(0, 1), (1, 2), (3, 4)]);

    let output = Command::new(&bin)
        .args(["wcc", "--input", graph.path().to_str().unwrap()])
        .output()
        .expect("failed to run");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let comps: Vec<u32> = stdout
        .trim()
        .lines()
        .map(|l| l.split_whitespace().nth(1).unwrap().parse().unwrap())
        .collect();

    assert_eq!(comps[0], comps[1]);
    assert_eq!(comps[1], comps[2]);
    assert_eq!(comps[3], comps[4]);
    assert_ne!(comps[0], comps[3]);
}

#[test]
fn test_wcc_parallel_cli() {
    let bin = ftn_binary();
    let graph = write_temp_graph(&[(0, 1), (1, 2), (3, 4)]);

    let output = Command::new(&bin)
        .args(["wcc", "--input", graph.path().to_str().unwrap(), "--parallel"])
        .output()
        .expect("failed to run");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let comps: Vec<u32> = stdout
        .trim()
        .lines()
        .map(|l| l.split_whitespace().nth(1).unwrap().parse().unwrap())
        .collect();

    assert_eq!(comps[0], comps[1]);
    assert_eq!(comps[1], comps[2]);
    assert_eq!(comps[3], comps[4]);
    assert_ne!(comps[0], comps[3]);
}

#[test]
fn test_pagerank_sequential_cli() {
    let bin = ftn_binary();
    let graph = write_temp_graph(&[(0, 1), (1, 2), (2, 0), (2, 3)]);

    let output = Command::new(&bin)
        .args(["pagerank", "--input", graph.path().to_str().unwrap()])
        .output()
        .expect("failed to run");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let ranks: Vec<f64> = stdout
        .trim()
        .lines()
        .map(|l| l.split_whitespace().nth(1).unwrap().parse().unwrap())
        .collect();

    let sum: f64 = ranks.iter().sum();
    assert!(
        (sum - 1.0).abs() < 0.01,
        "PageRank sum should be ~1.0, got {}",
        sum
    );
}

#[test]
fn test_pagerank_parallel_cli() {
    let bin = ftn_binary();
    let graph = write_temp_graph(&[(0, 1), (1, 2), (2, 0), (2, 3)]);

    let output = Command::new(&bin)
        .args([
            "pagerank",
            "--input",
            graph.path().to_str().unwrap(),
            "--parallel",
        ])
        .output()
        .expect("failed to run");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let ranks: Vec<f64> = stdout
        .trim()
        .lines()
        .map(|l| l.split_whitespace().nth(1).unwrap().parse().unwrap())
        .collect();

    let sum: f64 = ranks.iter().sum();
    assert!(
        (sum - 1.0).abs() < 0.01,
        "PageRank sum should be ~1.0, got {}",
        sum
    );
}

#[test]
fn test_bench_cli() {
    let bin = ftn_binary();
    let graph = write_temp_graph(&[(0, 1), (1, 2), (2, 0)]);

    let output = Command::new(&bin)
        .args([
            "bench",
            "--input",
            graph.path().to_str().unwrap(),
            "--threads",
            "1,2",
        ])
        .output()
        .expect("failed to run");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("algorithm,variant,threads,elapsed_ms"));
    assert!(stdout.contains("bfs"));
    assert!(stdout.contains("wcc"));
    assert!(stdout.contains("pagerank"));
}

#[test]
fn test_small_graph_file() {
    let bin = ftn_binary();

    let output = Command::new(&bin)
        .args(["bfs", "--input", "data/small.txt", "--source", "0"])
        .output()
        .expect("failed to run");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let lines: Vec<&str> = stdout.trim().lines().collect();
    assert_eq!(lines.len(), 15);

    for line in &lines[10..] {
        let dist: i32 = line.split_whitespace().nth(1).unwrap().parse().unwrap();
        assert_eq!(dist, -1, "Node in other component should be unreachable");
    }
}
