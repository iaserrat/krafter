pub mod assess;
pub mod calibrate;
pub mod coupling;
pub mod delta;
pub mod dup;
pub mod hotspot;
pub mod languages;
pub mod lint;
pub mod metrics;

use crate::engine::{self, FileAnalysis, FunctionMetrics, scan::Job};
use anyhow::Result;
use std::path::Path;

pub use repo::Ctx;

/// Analyze every tracked file the engine can parse (working-tree contents), in
/// parallel. Unparseable/oversized/binary files are dropped, never counted as
/// zero-complexity. Output is deterministic (sorted by path).
pub fn analyze_tracked(repo: &Path) -> Result<Vec<FileAnalysis>> {
    let listing = repo::git(repo, &["ls-files"])?;
    let jobs = listing
        .lines()
        .map(|rel| Job {
            rel: rel.to_string(),
            abs: repo.join(rel),
        })
        .collect();
    Ok(engine::scan::analyze_all(jobs))
}

/// Functions in `path` on one side of the change, guarded for size/binary;
/// empty if the file is absent there or unparseable. Shared by `delta`,
/// `assess` and the hooks, so the after side can be the working tree.
pub fn functions_on(side: &repo::Side, repo: &Path, path: &str) -> Vec<FunctionMetrics> {
    side.read(repo, path)
        .map(|b| engine::analyze(Path::new(path), b).functions)
        .unwrap_or_default()
}

/// Emit the single JSON result document to stdout (the agent parses this).
pub fn emit(v: &serde_json::Value) {
    println!(
        "{}",
        serde_json::to_string_pretty(v).unwrap_or_else(|_| v.to_string())
    );
}
