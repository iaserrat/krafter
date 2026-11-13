//! Git access and the guarded source reader shared by the quality and contract
//! commands. Thin `std::process` git wrappers (no git crate): every signal is a
//! function of repo state, so the same repo yields the same numbers.

mod base;
mod blob;
mod diff;
pub mod source;

pub use blob::blob_at;
pub use diff::{ChangedFile, changed_files};

use anyhow::{Context, Result, bail};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Git ref for the branch tip measured against the base.
pub const HEAD_REF: &str = "HEAD";

/// The `--repo` / `--base` flags of a repo-scoped command group.
#[derive(clap::Args)]
pub struct Flags {
    /// Repo root (default: git toplevel of the current directory).
    #[arg(long, global = true)]
    pub repo: Option<PathBuf>,

    /// Base ref to measure the branch against (default: origin/HEAD or main).
    #[arg(long, global = true)]
    pub base: Option<String>,
}

/// Run context shared by every repo-scoped command: the repo root and the base
/// ref the branch is measured against.
pub struct Ctx {
    pub repo: PathBuf,
    pub base: String,
}

impl Flags {
    /// Root: `--repo`, else `git rev-parse --show-toplevel`, else the cwd.
    /// Base: `--base`, else origin/HEAD, main, master, then "main" unchecked.
    pub fn resolve(self) -> Result<Ctx> {
        let repo = base::toplevel(self.repo)?;
        let base = self.base.unwrap_or_else(|| base::default_base(&repo));
        Ok(Ctx { repo, base })
    }
}

/// Run `git -C <repo> <args>` and return stdout, or bail with stderr.
/// `core.quotepath=false` keeps UTF-8 paths literal so they compare
/// byte-identically across git invocations (no octal-escaping skew).
pub fn git(repo: &Path, args: &[&str]) -> Result<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["-c", "core.quotepath=false"])
        .args(args)
        .output()
        .context("failed to invoke git (is it installed?)")?;
    if !out.status.success() {
        bail!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}
