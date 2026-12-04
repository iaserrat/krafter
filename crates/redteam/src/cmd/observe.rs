//! `krafter red-team observe` — the non-destructive proof: the probe did not fire
//! the sink, but the input reached it. Tails a log file or `docker logs` and
//! reports the first line matching a pattern after the probe.

use crate::cmd;
use regex::Regex;
use serde_json::json;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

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

// Tailing the evidence source: a log file from its current end, or a container's
// log stream.

/// Watch a file from its current end, so old lines never count as new proof.
fn file(path: &Path, pattern: &Regex, deadline: Instant) -> anyhow::Result<Option<String>> {
    let mut offset = std::fs::metadata(path)
        .map_err(|e| anyhow::anyhow!("--log {}: {e}", path.display()))?
        .len();
    while Instant::now() < deadline {
        let Ok(meta) = std::fs::metadata(path) else {
            break;
        };
        if meta.len() > offset {
            use std::io::{Read, Seek, SeekFrom};
            if let Ok(mut f) = std::fs::File::open(path) {
                let _ = f.seek(SeekFrom::Start(offset));
                let mut new = String::new();
                let _ = f.read_to_string(&mut new);
                offset = meta.len();
                if let Some(line) = new.lines().find(|l| pattern.is_match(l)) {
                    return Ok(Some(line.to_string()));
                }
            }
        }
        std::thread::sleep(Duration::from_millis(POLL_MS));
    }
    Ok(None)
}

/// `docker logs --follow --tail 0` for one container, stopped at the deadline.
fn docker(container: &str, pattern: &Regex, deadline: Instant) -> anyhow::Result<Option<String>> {
    let mut child = Command::new("docker")
        .args(["logs", "--follow", "--tail", "0", container])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| anyhow::anyhow!("docker logs needs the docker CLI: {e}"))?;
    let Some(stdout) = child.stdout.take() else {
        anyhow::bail!("docker logs produced no stream");
    };
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    let mut hit = None;
    while Instant::now() < deadline {
        match rx.recv_timeout(Duration::from_millis(POLL_MS)) {
            Ok(line) if pattern.is_match(&line) => {
                hit = Some(line);
                break;
            }
            Ok(_) => continue,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
            Err(_) => break,
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    Ok(hit)
}
