//! The linters a repository's own config asks for, and how each is invoked.
//! Nothing is installed and nothing is guessed: a config file names the linter.

use std::path::Path;
use std::process::Command;

/// One linter the repository's config asks for.
pub(super) struct Linter {
    pub name: &'static str,
    pub program: &'static str,
    pub args: &'static [&'static str],
}

const CLIPPY: Linter = Linter {
    name: "clippy",
    program: "cargo",
    args: &["clippy", "--message-format=json", "--quiet"],
};
const ESLINT: Linter = Linter {
    name: "eslint",
    program: "npx",
    args: &["eslint", "--format", "json", "."],
};
const RUFF: Linter = Linter {
    name: "ruff",
    program: "ruff",
    args: &["check", "--output-format", "json", "."],
};
const GOLANGCI: Linter = Linter {
    name: "golangci-lint",
    program: "golangci-lint",
    args: &["run", "--out-format", "json"],
};

/// Config files that select eslint.
const ESLINT_CONFIGS: &[&str] = &[
    "eslint.config.js",
    "eslint.config.mjs",
    "eslint.config.cjs",
    ".eslintrc",
    ".eslintrc.js",
    ".eslintrc.json",
];
/// Config files that select golangci-lint.
const GOLANGCI_CONFIGS: &[&str] = &[".golangci.yml", ".golangci.yaml", ".golangci.toml"];

/// The linters this repository's config files ask for.
pub(super) fn detect(repo: &Path) -> Vec<Linter> {
    let mut out = Vec::new();
    if repo.join("Cargo.toml").exists() {
        out.push(CLIPPY);
    }
    if ESLINT_CONFIGS.iter().any(|f| repo.join(f).exists()) {
        out.push(ESLINT);
    }
    let pyproject = std::fs::read_to_string(repo.join("pyproject.toml")).unwrap_or_default();
    if repo.join("ruff.toml").exists() || pyproject.contains("[tool.ruff") {
        out.push(RUFF);
    }
    if GOLANGCI_CONFIGS.iter().any(|f| repo.join(f).exists()) {
        out.push(GOLANGCI);
    }
    out
}

pub(super) fn run(linter: &Linter, repo: &Path) -> std::io::Result<std::process::Output> {
    Command::new(linter.program)
        .args(linter.args)
        .current_dir(repo)
        .output()
}
