//! One-line reads of repository state: branch, diffstat, uncommitted count,
//! language of a path, and the cache state the calibration is in.

use anyhow::Result;
use std::path::Path;

const SHORT_SHA: usize = 7;
/// Unmeasured paths named before the line says "and N more".
const MAX_UNMEASURED_SHOWN: usize = 4;

pub(super) fn branch(repo: &Path) -> String {
    repo::git(repo, &["rev-parse", "--abbrev-ref", "HEAD"])
        .map(|b| b.trim().to_string())
        .unwrap_or_else(|_| "-".to_string())
}

pub(super) fn short(sha: &str) -> String {
    sha.trim().chars().take(SHORT_SHA).collect()
}

pub(super) fn diffstat(repo: &Path, base: &str) -> Result<(u64, u64)> {
    let out = repo::git(repo, &["diff", "--shortstat", base])?;
    let number_before = |needle: &str| -> u64 {
        out.split(',')
            .find(|part| part.contains(needle))
            .and_then(|part| part.split_whitespace().next())
            .and_then(|n| n.parse().ok())
            .unwrap_or(0)
    };
    Ok((number_before("insertion"), number_before("deletion")))
}

pub(super) fn uncommitted_count(repo: &Path) -> usize {
    repo::git(repo, &["status", "--porcelain"])
        .map(|out| out.lines().count())
        .unwrap_or(0)
}

pub(super) fn language_of(path: &str) -> Option<&'static str> {
    let ext = path.rsplit('.').next()?;
    Some(match ext {
        "rs" => "rust",
        "ts" | "tsx" => "typescript",
        "js" | "jsx" | "mjs" | "cjs" => "javascript",
        "py" => "python",
        "go" => "go",
        "java" => "java",
        "kt" | "kts" => "kotlin",
        "c" | "h" => "c",
        "cc" | "cpp" | "hpp" => "cpp",
        "rb" => "ruby",
        "php" => "php",
        _ => return None,
    })
}

pub(super) fn unmeasured_line(unmeasured: &[&String], total: usize) -> String {
    if unmeasured.is_empty() {
        return "none".to_string();
    }
    let shown: Vec<String> = unmeasured
        .iter()
        .take(MAX_UNMEASURED_SHOWN)
        .map(|p| format!("`{p}`"))
        .collect();
    if unmeasured.len() > MAX_UNMEASURED_SHOWN && total > shown.len() {
        format!(
            "{} and {} more",
            shown.join(", "),
            unmeasured.len() - shown.len()
        )
    } else {
        shown.join(", ")
    }
}

pub(super) fn version_string() -> String {
    option_env!("KRAFTER_VERSION").unwrap_or("dev").to_string()
}

pub(super) fn cache_state(ctx: &repo::Ctx) -> &'static str {
    match quality::calibration::load_or_build(ctx) {
        Ok(_) => "warm",
        Err(_) => "cold",
    }
}
