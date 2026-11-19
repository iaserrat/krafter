//! One diagnostic shape for every linter, and the line filter that keeps only
//! what the change touched.

pub(super) mod cargo;
pub(super) mod go;
pub(super) mod node;
pub(super) mod python;

use std::collections::{BTreeMap, BTreeSet};

pub(super) struct Diagnostic {
    pub rule: String,
    pub path: String,
    pub line: u64,
    pub message: String,
    pub severity: &'static str,
}

/// Parse one linter's JSON. An unrecognised shape yields nothing rather than a
/// guessed position, and the linter's exit code still tells the truth.
pub(super) fn parse(linter: &str, text: &str) -> Vec<Diagnostic> {
    match linter {
        "clippy" => cargo::clippy(text),
        "eslint" => node::eslint(text),
        "ruff" => python::ruff(text),
        "golangci-lint" => go::golangci(text),
        _ => Vec::new(),
    }
}

/// A diagnostic counts only when its line is one the change touched. Linters
/// print absolute paths; the scope map is repo-relative.
pub(super) fn touched(lines: &BTreeMap<String, Vec<u32>>, path: &str, line: u64) -> bool {
    let candidates: BTreeSet<&str> = lines.keys().map(String::as_str).collect();
    let path = path.replace('\\', "/");
    let Some(key) = candidates
        .iter()
        .find(|key| path.ends_with(**key) || **key == path)
    else {
        return false;
    };
    lines
        .get(*key)
        .is_some_and(|touched| touched.contains(&(line as u32)))
}
