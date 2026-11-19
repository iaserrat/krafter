//! `krafter diff` — the scope's unified diff, so a probe written as a grep over
//! a patch (`krafter diff | grep -nE '<pattern>'`) sees exactly what every other
//! command measures.

use anyhow::Result;

#[derive(clap::Args)]
pub struct Args {
    /// Repo root (default: git toplevel of the current directory).
    #[arg(long)]
    pub repo: Option<std::path::PathBuf>,
}

pub fn run(a: Args) -> Result<()> {
    let ctx = repo::Flags {
        repo: a.repo,
        base: None,
        scope: None,
    }
    .resolve()?;
    // A downstream `grep`/`head` closing the pipe is the documented usage, not
    // an error: ignore the failed write instead of panicking on EPIPE.
    let diff = ctx.scope.diff_text(&ctx.repo, &ctx.base)?;
    let _ = std::io::Write::write_all(&mut std::io::stdout(), diff.as_bytes());
    Ok(())
}
