//! `krafter red-team up` — boot the repository's local stack and report the URL
//! a probe should use. Docker Compose only: a package script or Makefile target
//! is started by the user, because a tool that backgrounds their dev server and
//! forgets to stop it leaves a process behind. Requires `--mutating`.

use crate::cmd;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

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
    let Some(file) = a.file.or_else(|| file(&repo_ctx.repo)) else {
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
    let ports = published_ports(&file)?;
    let url = ports.iter().copied().find_map(wait);
    let url = url.ok_or_else(|| {
        anyhow::anyhow!(
            "the stack is up but no published port answered {} on 127.0.0.1 (ports tried: {:?})",
            PATHS.join(", "),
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

// The compose file at the repository root, and the host ports it publishes.

/// Compose file names, in the order Docker Compose itself looks for them.
const NAMES: &[&str] = &[
    "docker-compose.yml",
    "docker-compose.yaml",
    "compose.yml",
    "compose.yaml",
];
/// A published mapping is `host:container`, or `ip:host:container`: the host
/// port is the second field from the right either way.
const HOST_FROM_RIGHT: usize = 1;

fn file(repo: &Path) -> Option<PathBuf> {
    NAMES
        .iter()
        .map(|name| repo.join(name))
        .find(|path| path.exists())
}

/// Host ports the compose file publishes, in file order.
fn published_ports(file: &Path) -> anyhow::Result<Vec<u16>> {
    let text = std::fs::read_to_string(file)?;
    let mut ports: Vec<u16> = Vec::new();
    for line in text.lines() {
        let trimmed = line
            .trim()
            .trim_start_matches("- ")
            .trim_matches(['"', '\'']);
        // `"8080:80"`, `127.0.0.1:8080:80`, or a bare `8080`.
        let host = trimmed
            .split(':')
            .rev()
            .nth(HOST_FROM_RIGHT)
            .unwrap_or(trimmed);
        if let Ok(port) = host.trim().parse::<u16>()
            && port != 0
        {
            ports.push(port);
        }
    }
    ports.sort_unstable();
    ports.dedup();
    Ok(ports)
}

// Waiting for a published port to answer: the stack is up when one health path
// returns 200.

/// Paths a dev stack commonly answers on.
const PATHS: &[&str] = &["/", "/health", "/healthz", "/api/health"];
const HEALTH_TIMEOUT_MS: u64 = 2_000;
const BOOT_TIMEOUT_S: u64 = 180;
const POLL_S: u64 = 1;

/// The base URL of the first health path that answers on `port`.
fn wait(port: u16) -> Option<String> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_millis(HEALTH_TIMEOUT_MS))
        .build()
        .ok()?;
    let deadline = Instant::now() + Duration::from_secs(BOOT_TIMEOUT_S);
    while Instant::now() < deadline {
        for path in PATHS {
            let url = format!("http://127.0.0.1:{port}{path}");
            if let Ok(response) = client.get(&url).send()
                && response.status().is_success()
            {
                return Some(format!("http://127.0.0.1:{port}"));
            }
        }
        std::thread::sleep(Duration::from_secs(POLL_S));
    }
    None
}
