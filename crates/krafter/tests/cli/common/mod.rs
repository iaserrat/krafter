//! Test harness: a throwaway git repo and the real `krafter` binary, driven the
//! way a skill or hook drives it.
#![allow(dead_code)]

mod run;

pub use run::{Ran, git, run, run_env};

use tempfile::TempDir;

pub struct Repo {
    pub dir: TempDir,
}

impl Repo {
    pub fn new() -> Repo {
        let dir = tempfile::tempdir().unwrap();
        git(dir.path(), &["init", "-q", "-b", "main"]);
        git(dir.path(), &["config", "user.email", "t@example.com"]);
        git(dir.path(), &["config", "user.name", "Test"]);
        Repo { dir }
    }

    pub fn write(&self, rel: &str, content: &str) {
        let path = self.dir.path().join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(path, content).unwrap();
    }

    pub fn read(&self, rel: &str) -> String {
        std::fs::read_to_string(self.dir.path().join(rel)).unwrap_or_default()
    }

    pub fn exists(&self, rel: &str) -> bool {
        self.dir.path().join(rel).exists()
    }

    pub fn commit_all(&self, message: &str) {
        git(self.dir.path(), &["add", "-A"]);
        git(self.dir.path(), &["commit", "-q", "-m", message]);
    }

    /// Run a `krafter` subcommand with the repo as the working directory.
    pub fn run(&self, args: &[&str]) -> Ran {
        run(self.dir.path(), args, None)
    }

    /// Same, with JSON on stdin, the way the host calls a hook.
    pub fn hook(&self, args: &[&str], input: &str) -> Ran {
        run(self.dir.path(), args, Some(input))
    }

    /// Same, with the environment the host sets for a hook.
    pub fn with_env(&self, args: &[&str], input: Option<&str>, env: &[(&str, &str)]) -> Ran {
        run_env(self.dir.path(), args, input, env)
    }
}

/// A repository one commit deep with a published package, so contract, quality
/// and triage all have something to measure.
pub fn seeded() -> Repo {
    let repo = Repo::new();
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"tally\"\nversion = \"1.2.0\"\n\n[lib]\npath = \"src/lib.rs\"\n",
    );
    repo.write(
        "src/lib.rs",
        "pub fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n",
    );
    repo.commit_all("initial");
    repo
}

/// A path inside the harness repo, for tests that need the file on disk.
pub fn path_in(repo: &Repo, rel: &str) -> std::path::PathBuf {
    repo.dir.path().join(rel)
}
