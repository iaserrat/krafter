//! eslint: one JSON array, one object per file, one entry per message.

use super::Diagnostic;
use serde_json::Value;

/// eslint's numeric severity for an error; anything else is a warning.
const ERROR: u64 = 2;

pub(crate) fn eslint(text: &str) -> Vec<Diagnostic> {
    let Ok(rows) = serde_json::from_str::<Value>(text) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for file in rows.as_array().into_iter().flatten() {
        let path = file["filePath"].as_str().unwrap_or_default().to_string();
        for message in file["messages"].as_array().into_iter().flatten() {
            out.push(Diagnostic {
                rule: message["ruleId"].as_str().unwrap_or("eslint").to_string(),
                path: path.clone(),
                line: message["line"].as_u64().unwrap_or(0),
                message: message["message"].as_str().unwrap_or_default().to_string(),
                severity: if message["severity"].as_u64().unwrap_or(1) == ERROR {
                    "error"
                } else {
                    "warning"
                },
            });
        }
    }
    out
}
