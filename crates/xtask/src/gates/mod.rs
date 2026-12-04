//! The gates and the file walk they share. Paths in violations are relative to
//! the workspace root so they stay clickable.
mod loc;
mod magic;
mod oracle;
mod positionals;

use regex::Regex;
use std::path::{Path, PathBuf};

/// One gate: a heading printed above its violations, and the check itself.
pub struct Gate {
    pub message: &'static str,
    pub run: fn(&Path) -> Vec<String>,
}

pub const ALL: &[Gate] = &[loc::GATE, magic::GATE, positionals::GATE, oracle::GATE];

/// Crates whose production code follows the measurement rules (quality-style).
const MEASURE_SRC: &[&str] = &[
    "crates/krafter/src",
    "crates/repo/src",
    "crates/quality/src",
    "crates/contract/src",
];
const REDTEAM_SRC: &str = "crates/redteam/src";

/// Every `.rs` file under `dir`, sorted, as paths relative to `root`.
fn rust_files(root: &Path, dir: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    walk(&root.join(dir), &mut out);
    out.sort();
    out.into_iter()
        .filter_map(|p| p.strip_prefix(root).ok().map(Path::to_path_buf))
        .collect()
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for path in entries.flatten().map(|e| e.path()) {
        if path.is_dir() {
            walk(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Production files: unit-test files (`tests.rs`) are exempt from literal rules.
fn production_files(root: &Path, dirs: &[&str]) -> Vec<PathBuf> {
    dirs.iter()
        .flat_map(|d| rust_files(root, d))
        .filter(|p| p.file_name().is_some_and(|n| n != "tests.rs"))
        .collect()
}

/// `path:line: text` for every line of every file matching `re` and passing `keep`.
fn grep(root: &Path, files: &[PathBuf], re: &Regex, keep: fn(&str) -> bool) -> Vec<String> {
    let mut hits = Vec::new();
    for rel in files {
        let Ok(text) = std::fs::read_to_string(root.join(rel)) else {
            continue;
        };
        for (i, line) in production_lines(&text).enumerate() {
            if re.is_match(line) && keep(line) {
                hits.push(format!("{}:{}: {}", rel.display(), i + 1, line.trim()));
            }
        }
    }
    hits
}

/// The lines before a file's inline test module, which sits last in the file.
fn production_lines(text: &str) -> impl Iterator<Item = &str> {
    let end = test_module_start(text).unwrap_or(text.len());
    text[..end].lines()
}

/// Byte offset of a trailing `#[cfg(test)] mod name {` block.
fn test_module_start(text: &str) -> Option<usize> {
    let re = Regex::new(r"(?m)^#\[cfg\(test\)\]\nmod \w+ \{").expect("valid pattern");
    re.find(text).map(|m| m.start())
}

fn any_line(_: &str) -> bool {
    true
}
