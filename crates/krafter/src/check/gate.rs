//! One gate per section, and the rule for which gate wins the headline.

use super::live::{live, reasons};
use super::{CLONE_LINES, COUPLING_CONFIDENCE, FAIL, PASS, WARN};
use serde_json::Value;

pub fn quality_gate(quality: &Value, dup: &Value, coupling: &Value) -> &'static str {
    let candidates = live(quality["candidates"].as_array());
    let hotspot_regression = candidates
        .iter()
        .any(|c| c["in_hotspot"] == true && reasons(c).iter().any(|r| r == "REGRESSION_ABOVE_P95"));
    if hotspot_regression {
        return FAIL;
    }
    let warned = candidates.iter().any(|c| {
        reasons(c)
            .iter()
            .any(|r| r == "REGRESSION_ABOVE_P95" || r == "NEW_COMPLEXITY_HIGH")
    }) || live(dup["clone_groups"].as_array())
        .iter()
        .any(|g| g["line_length"].as_u64().unwrap_or(0) > CLONE_LINES)
        || live(coupling["pairs"].as_array()).iter().any(|p| {
            p["status"] == "missed"
                && p["confidence_a_to_b"].as_f64().unwrap_or(0.0) >= COUPLING_CONFIDENCE
        });
    if warned { WARN } else { PASS }
}

pub fn contract_gate(contract: &Value, version: &Value) -> &'static str {
    if version["status"] == contract::pkg::INSUFFICIENT {
        return FAIL;
    }
    if live(contract["candidates"].as_array())
        .iter()
        .any(|c| c["breaking"] == true)
    {
        return WARN;
    }
    PASS
}

pub fn surface_gate(surface: &Value) -> &'static str {
    let changed = live(surface["changed"].as_array());
    let exposed_entry = changed
        .iter()
        .any(|c| c["class"] == "entry_point" && c["actor"] != "admin" && c["actor"] != "elevated");
    let input_sink = changed.iter().any(|c| c["class"] == "sink");
    if exposed_entry || input_sink {
        WARN
    } else {
        PASS
    }
}

/// The bump the contract change requires, from the semver impact it measured.
pub fn required_bump(contract: &Value) -> &str {
    match contract["semver_impact"].as_str().unwrap_or("none") {
        "major" => "major",
        "minor" => "minor",
        _ => "none",
    }
}

/// Every distinct unmeasured path from the given sections.
pub fn union(parts: &[&Value]) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    for part in parts {
        if let Some(rows) = part.as_array() {
            for row in rows {
                if !out.contains(row) {
                    out.push(row.clone());
                }
            }
        }
    }
    out
}

/// The worse of two gates.
pub fn max(a: &'static str, b: &'static str) -> &'static str {
    if gate_rank(a) >= gate_rank(b) { a } else { b }
}

pub fn gate_rank(gate: &str) -> u8 {
    match gate {
        FAIL => 2,
        WARN => 1,
        _ => 0,
    }
}
