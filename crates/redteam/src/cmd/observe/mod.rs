//! `krafter red-team observe` — the non-destructive proof: the probe did not fire
//! the sink, but the input reached it. Tails a log file or `docker logs` and
//! reports the first line matching a pattern after the probe.

use crate::cmd;
use regex::Regex;
use serde_json::json;
use std::path::Path;
use std::time::{Duration, Instant};
use watch::{docker, file};

mod watch;

const DEFAULT_TIMEOUT_MS: u64 = 10_000;
const POLL_MS: u64 = 50;
const DOCKER_PREFIX: &str = "docker:";

#[derive(clap::Args)]
pub struct Args {
    /// Where to watch: a log file path, or `docker:<container>`.
    #[arg(long)]
    pub log: String,

    /// Regular expression the observed line must match.
    #[arg(long)]
    pub pattern: String,

    /// How long to watch before giving up.
    #[arg(long, default_value_t = DEFAULT_TIMEOUT_MS)]
    pub timeout_ms: u64,
}

pub fn run(a: Args) -> anyhow::Result<()> {
    let pattern = Regex::new(&a.pattern)
        .map_err(|e| anyhow::anyhow!("--pattern is not a valid regex: {e}"))?;
    let deadline = Instant::now() + Duration::from_millis(a.timeout_ms);
    let hit = if let Some(container) = a.log.strip_prefix(DOCKER_PREFIX) {
        docker(container, &pattern, deadline)?
    } else {
        file(Path::new(&a.log), &pattern, deadline)?
    };
    let matched = hit.is_some();
    cmd::emit(&json!({
        "tool": "observe",
        "schema": "krafter.red-team.observe/v1",
        "source": a.log,
        "pattern": a.pattern,
        "matched": matched,
        "line": hit,
        "note": if matched {
            "input reached the sink: quote this line in the ledger row"
        } else {
            "no line matched before the timeout: this is not proof the input was rejected"
        },
    }));
    Ok(())
}
