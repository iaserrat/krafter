//! Git access and the guarded source reader shared by the quality, contract and
//! red-team commands. Thin `std::process` git wrappers (no git crate): every
//! signal is a function of repo state, so the same repo yields the same numbers.

pub mod accepted;
mod base;
mod blob;
mod diff;
pub mod id;
mod scope;
pub mod session;
mod side;
pub mod source;

pub use blob::blob_at;
pub use diff::{ChangedFile, changed_files};
pub use scope::Scope;
pub use side::Side;

/// `$KRAFTER_HOME`, else `$HOME/.krafter`: builds, caches and the fallback config.
pub fn home() -> Option<std::path::PathBuf> {
    std::env::var_os("KRAFTER_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".krafter")))
}

use anyhow::{Context, Result, bail};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Git ref for the branch tip measured against the base.
pub const HEAD_REF: &str = "HEAD";

/// The `--repo` / `--base` / `--scope` flags of a repo-scoped command group.
#[derive(clap::Args)]
pub struct Flags {
    /// Repo root (default: git toplevel of the current directory).
    #[arg(long, global = true)]
    pub repo: Option<PathBuf>,

    /// Base ref to measure the change against (default: origin/HEAD or main).
    #[arg(long, global = true)]
    pub base: Option<String>,

    /// What to measure: worktree (default), staged, branch, session,
    /// commit:<rev>, range:<a>..<b>, paths:<glob>, pr:<n>.
    #[arg(long, global = true)]
    pub scope: Option<String>,
}

/// Run context shared by every repo-scoped command: the repo root, the base ref
/// the change is measured against, and the scope that names both sides.
pub struct Ctx {
    pub repo: PathBuf,
    pub base: String,
    pub scope: Scope,
}

impl Flags {
    /// Root: `--repo`, else `git rev-parse --show-toplevel`, else the cwd.
    /// Base: `--base`, else origin/HEAD, main, master, then "main" unchecked.
    /// Scope: `--scope`, else worktree.
    pub fn resolve(self) -> Result<Ctx> {
        let repo = base::toplevel(self.repo)?;
        let base = self.base.unwrap_or_else(|| base::default_base(&repo));
        let scope = Scope::parse(self.scope.as_deref().unwrap_or("worktree"))?;
        Ok(Ctx { repo, base, scope })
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
