//! Tailing the evidence source: a log file from its current end, or a container's
//! log stream.

use regex::Regex;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::POLL_MS;

/// Watch a file from its current end, so old lines never count as new proof.
pub(super) fn file(
    path: &Path,
    pattern: &Regex,
    deadline: Instant,
) -> anyhow::Result<Option<String>> {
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
pub(super) fn docker(
    container: &str,
    pattern: &Regex,
    deadline: Instant,
) -> anyhow::Result<Option<String>> {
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
