//! Test harness: build a throwaway git repo, drive the real compiled `krafter contract`
//! binary against it, and parse its JSON stdout (the agent's contract).
// Each test file is its own crate, so some helpers are unused per-crate.
#![allow(dead_code, unused_imports)]

use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

mod run;
pub use run::{Run, candidate, run_contract, run_contract_code};

pub struct Repo {
    dir: TempDir,
}

impl Repo {
    pub fn new() -> Repo {
        let dir = tempfile::tempdir().unwrap();
        git(dir.path(), &["init", "-q", "-b", "main"]);
        git(dir.path(), &["config", "user.email", "t@example.com"]);
        git(dir.path(), &["config", "user.name", "Test"]);
        Repo { dir }
    }

    pub fn path(&self) -> &Path {
        self.dir.path()
    }

    pub fn write(&self, rel: &str, content: &str) {
        let p = self.path().join(rel);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(p, content).unwrap();
    }

    pub fn remove(&self, rel: &str) {
        std::fs::remove_file(self.path().join(rel)).unwrap();
    }

    pub fn commit_all(&self, msg: &str) {
        git(self.path(), &["add", "-A"]);
        git(self.path(), &["commit", "-q", "-m", msg]);
    }

    pub fn checkout_new(&self, branch: &str) {
        git(self.path(), &["checkout", "-q", "-b", branch]);
    }
}

pub fn git(repo: &Path, args: &[&str]) {
    let status = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .env("GIT_AUTHOR_DATE", "2020-01-01T00:00:00")
        .env("GIT_COMMITTER_DATE", "2020-01-01T00:00:00")
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?} failed");
}
