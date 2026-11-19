//! clippy: one JSON object per line of `cargo clippy --message-format=json`.

use super::Diagnostic;
use serde_json::Value;

/// Levels that restate or explain another message rather than report a finding.
const NOISE: &[&str] = &["note", "help"];

pub(crate) fn clippy(text: &str) -> Vec<Diagnostic> {
    text.lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|v| v["reason"] == "compiler-message")
        .filter_map(|v| message(&v))
        .collect()
}

fn message(v: &Value) -> Option<Diagnostic> {
    let message = &v["message"];
    let level = message["level"].as_str()?;
    if NOISE.contains(&level) {
        return None;
    }
    let span = message["spans"].as_array()?.first()?.clone();
    Some(Diagnostic {
        rule: message["code"]["code"]
            .as_str()
            .unwrap_or("clippy")
            .to_string(),
        path: span["file_name"].as_str()?.to_string(),
        line: span["line_start"].as_u64().unwrap_or(0),
        message: message["message"].as_str().unwrap_or_default().to_string(),
        severity: if level == "error" { "error" } else { "warning" },
    })
}
