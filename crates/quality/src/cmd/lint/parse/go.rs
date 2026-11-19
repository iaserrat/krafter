//! golangci-lint: one JSON object with an `Issues` array of positioned issues.

use super::Diagnostic;
use serde_json::Value;

pub(super) fn golangci(text: &str) -> Vec<Diagnostic> {
    let Ok(root) = serde_json::from_str::<Value>(text) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for issue in root["Issues"].as_array().into_iter().flatten() {
        let Some(position) = issue["Pos"].as_object() else {
            continue;
        };
        out.push(Diagnostic {
            rule: issue["FromLinter"]
                .as_str()
                .unwrap_or("golangci")
                .to_string(),
            path: position
                .get("Filename")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            line: position.get("Line").and_then(Value::as_u64).unwrap_or(0),
            message: issue["Text"].as_str().unwrap_or_default().to_string(),
            severity: "warning",
        });
    }
    out
}
