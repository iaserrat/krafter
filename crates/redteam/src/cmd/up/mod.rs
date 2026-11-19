//! `krafter red-team up` — boot the repository's local stack and report the URL
//! a probe should use. Docker Compose only: a package script or Makefile target
//! is started by the user, because a tool that backgrounds their dev server and
//! forgets to stop it leaves a process behind. Requires `--mutating`.

mod compose;
mod health;

use crate::cmd;
use serde_json::json;
use std::process::Command;

#[derive(clap::Args)]
pub struct Args {
    /// Compose file (default: docker-compose.yml, docker-compose.yaml,
    /// compose.yml or compose.yaml at the repository root).
    #[arg(long)]
    pub file: Option<std::path::PathBuf>,

    /// Repository root (default: git toplevel of the current directory).
    #[arg(long)]
    pub repo: Option<std::path::PathBuf>,
}

pub fn run(a: Args, mutating: bool) -> anyhow::Result<()> {
    let repo_ctx = repo::Flags {
        repo: a.repo.clone(),
        base: None,
        scope: None,
    }
    .resolve()?;
    let Some(file) = a.file.or_else(|| compose::file(&repo_ctx.repo)) else {
        anyhow::bail!(
            "no docker-compose file at the repository root; boot the stack yourself and pass --base-url"
        );
    };
    if !mutating {
        anyhow::bail!("up starts containers: pass --mutating after the user agrees");
    }
    let status = Command::new("docker")
        .args(["compose", "-f"])
        .arg(&file)
        .args(["up", "-d", "--wait"])
        .status()
        .map_err(|e| anyhow::anyhow!("docker compose needs the docker CLI: {e}"))?;
    if !status.success() {
        anyhow::bail!("docker compose up failed for {}", file.display());
    }
    let ports = compose::published_ports(&file)?;
    let url = ports.iter().copied().find_map(health::wait);
    let url = url.ok_or_else(|| {
        anyhow::anyhow!(
            "the stack is up but no published port answered {} on 127.0.0.1 (ports tried: {:?})",
            health::PATHS.join(", "),
            ports
        )
    })?;
    cmd::emit(&json!({
        "tool": "up",
        "schema": "krafter.red-team.up/v1",
        "file": file.to_string_lossy(),
        "ports": ports,
        "base_url": url,
        "note": "the stack stays up; stop it with `docker compose down`",
    }));
    Ok(())
}
