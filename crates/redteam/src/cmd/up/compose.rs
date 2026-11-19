//! The compose file at the repository root, and the host ports it publishes.

use std::path::{Path, PathBuf};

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

pub(super) fn file(repo: &Path) -> Option<PathBuf> {
    NAMES
        .iter()
        .map(|name| repo.join(name))
        .find(|path| path.exists())
}

/// Host ports the compose file publishes, in file order.
pub(super) fn published_ports(file: &Path) -> anyhow::Result<Vec<u16>> {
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
