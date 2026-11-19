//! Candidates the team has not accepted: what every gate and every line looks at.

use serde_json::Value;

pub fn live(rows: Option<&Vec<Value>>) -> Vec<&Value> {
    rows.map(|rows| rows.iter().filter(|r| r["accepted"] != true).collect())
        .unwrap_or_default()
}

/// Every finding id in the document, for the hooks' once-per-session rule.
pub fn ids(doc: &Value) -> Vec<String> {
    let mut out = Vec::new();
    for (section, key) in [
        ("quality", "candidates"),
        ("contract", "candidates"),
        ("surface", "changed"),
    ] {
        for row in live(doc[section][key].as_array()) {
            if let Some(id) = row["id"].as_str() {
                out.push(id.to_string());
            }
        }
    }
    out
}

/// The reason codes on one candidate.
pub fn reasons(candidate: &Value) -> Vec<String> {
    candidate["reasons"]
        .as_array()
        .map(|rows| {
            rows.iter()
                .filter_map(|s| s.as_str())
                .map(String::from)
                .collect()
        })
        .unwrap_or_default()
}
