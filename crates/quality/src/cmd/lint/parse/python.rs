//! ruff: one JSON array of findings with a `location.row`.

use super::Diagnostic;
use serde_json::Value;

pub(super) fn ruff(text: &str) -> Vec<Diagnostic> {
    let Ok(rows) = serde_json::from_str::<Value>(text) else {
        return Vec::new();
    };
    rows.as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| {
            Some(Diagnostic {
                rule: row["code"].as_str()?.to_string(),
                path: row["filename"].as_str()?.to_string(),
                line: row["location"]["row"].as_u64().unwrap_or(0),
                message: row["message"].as_str().unwrap_or_default().to_string(),
                severity: "warning",
            })
        })
        .collect()
}
