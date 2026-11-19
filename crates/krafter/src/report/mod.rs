//! `krafter report` — where a skill writes its Markdown, and the one HTML file
//! a person reads. The HTML is self-contained: inline CSS, no network.

use anyhow::{Context, Result};
use std::path::PathBuf;

mod date;
mod html;

const GITIGNORE: &str = "reports/";

#[derive(clap::Args)]
pub struct Args {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(clap::Subcommand)]
enum Cmd {
    /// Print the Markdown path for a skill, creating the directory.
    Path(PathArgs),
    /// Render a Markdown report to one self-contained HTML file.
    Render(RenderArgs),
}

#[derive(clap::Args)]
pub struct PathArgs {
    /// Skill the report belongs to: check, quality, contract or red-team.
    skill: String,
    /// Repo root (default: git toplevel of the current directory).
    #[arg(long)]
    repo: Option<PathBuf>,
}

#[derive(clap::Args)]
pub struct RenderArgs {
    /// Markdown report to render.
    file: PathBuf,
    /// Open the result in the default browser.
    #[arg(long)]
    open: bool,
}

pub fn run(a: Args) -> Result<()> {
    match a.cmd {
        Cmd::Path(p) => println!("{}", path(&p)?),
        Cmd::Render(r) => {
            let html = html::render(&r.file)?;
            println!("{}", html.display());
            if r.open {
                html::open(&html);
            }
        }
    }
    Ok(())
}

/// `.krafter/reports/<skill>-<branch>-<date>.md`, with `reports/` gitignored.
fn path(a: &PathArgs) -> Result<String> {
    let ctx = repo::Flags {
        repo: a.repo.clone(),
        base: None,
        scope: None,
    }
    .resolve()?;
    let branch = repo::git(&ctx.repo, &["rev-parse", "--abbrev-ref", "HEAD"])
        .map(|b| b.trim().replace('/', "-"))
        .unwrap_or_else(|_| "unknown".to_string());
    let dir = ctx.repo.join(".krafter").join("reports");
    std::fs::create_dir_all(&dir).context("create .krafter/reports")?;
    let ignore = ctx.repo.join(".krafter").join(".gitignore");
    let existing = std::fs::read_to_string(&ignore).unwrap_or_default();
    if !existing.lines().any(|l| l.trim() == GITIGNORE) {
        let mut text = existing;
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(GITIGNORE);
        text.push('\n');
        std::fs::write(&ignore, text).context("write .krafter/.gitignore")?;
    }
    Ok(dir
        .join(format!("{}-{branch}-{}.md", a.skill, date::today()))
        .to_string_lossy()
        .to_string())
}
