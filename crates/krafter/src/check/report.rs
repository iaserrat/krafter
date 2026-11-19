//! The two rendered forms: at most ten lines for a hook, or a Markdown table.

use super::live::live;
use super::live::reasons;
use super::{BRIEF_LINES, PASS};
use serde_json::Value;
use std::fmt::Write;

/// At most ten lines, for a hook to paste into context.
pub fn brief(doc: &Value) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "krafter check [{}]: quality {} · contract {} · surface {}",
        doc["gate"].as_str().unwrap_or(PASS),
        doc["quality"]["gate"].as_str().unwrap_or(PASS),
        doc["contract"]["gate"].as_str().unwrap_or(PASS),
        doc["surface"]["gate"].as_str().unwrap_or(PASS),
    );
    let mut lines = 0;
    for (section, key) in [
        ("quality", "candidates"),
        ("contract", "candidates"),
        ("surface", "changed"),
    ] {
        for row in live(doc[section][key].as_array()) {
            if lines == BRIEF_LINES - 1 {
                let _ = writeln!(out, "- and more; run /krafter:check");
                return out;
            }
            let _ = writeln!(
                out,
                "- {} `{}:{}` {} {}",
                section,
                row["path"].as_str().unwrap_or("-"),
                row["line"]
                    .as_u64()
                    .or_else(|| row["start_line"].as_u64())
                    .unwrap_or(0),
                row["id"].as_str().unwrap_or("-"),
                first_reason(row),
            );
            lines += 1;
        }
    }
    out
}

fn first_reason(row: &Value) -> String {
    reasons(row)
        .first()
        .map(|r| r.to_string())
        .or_else(|| row["reason"].as_str().map(String::from))
        .or_else(|| row["class"].as_str().map(String::from))
        .unwrap_or_default()
}

/// The same facts as a Markdown table set, for a report body.
pub fn markdown(doc: &Value) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "| section | gate | finding |\n|---|---|---|\n| quality | {} | {} candidate(s) |\n| contract | {} | {} change(s), semver {} |\n| surface | {} | {} changed item(s) |\n",
        doc["quality"]["gate"].as_str().unwrap_or(PASS),
        doc["quality"]["candidates"]
            .as_array()
            .map(Vec::len)
            .unwrap_or(0),
        doc["contract"]["gate"].as_str().unwrap_or(PASS),
        doc["contract"]["candidates"]
            .as_array()
            .map(Vec::len)
            .unwrap_or(0),
        doc["contract"]["semver_impact"].as_str().unwrap_or("none"),
        doc["surface"]["gate"].as_str().unwrap_or(PASS),
        doc["surface"]["changed"]
            .as_array()
            .map(Vec::len)
            .unwrap_or(0),
    );
    out
}
