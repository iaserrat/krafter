//! Shared payload loading for the request-driven probes.

use std::path::Path;

/// `--payloads a,b,c`, a `--wordlist` file, or the probe's built-in set.
pub fn load(
    inline: &Option<String>,
    wordlist: Option<&Path>,
    default: &[&'static str],
) -> anyhow::Result<Vec<String>> {
    if let Some(path) = wordlist {
        let text = std::fs::read_to_string(path)?;
        return Ok(text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect());
    }
    if let Some(inline) = inline {
        let payloads: Vec<String> = inline
            .split(',')
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty())
            .collect();
        if payloads.is_empty() {
            anyhow::bail!("--payloads is empty");
        }
        return Ok(payloads);
    }
    Ok(default.iter().map(|p| p.to_string()).collect())
}
