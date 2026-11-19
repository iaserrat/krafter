//! What a probe's result document means for the ledger row it names.

use super::{COULD_NOT_REPRODUCE, EXCERPT_CHARS, INCONCLUSIVE, PROVEN, UNKNOWN};

/// A probe document's verdict, mapped to a ledger status. The document either
/// carries `verdict` (most probes) or `signal` (timing).
pub fn status_from_document(doc: &serde_json::Value) -> &'static str {
    if let Some(signal) = doc.get("signal").and_then(|s| s.as_bool()) {
        return if signal { PROVEN } else { COULD_NOT_REPRODUCE };
    }
    let Some(text) = doc.get("verdict").and_then(|v| v.as_str()) else {
        return INCONCLUSIVE;
    };
    let lower = text.to_lowercase();
    if lower.contains("inconclusive") || lower.contains("error") {
        INCONCLUSIVE
    } else if lower.contains("safe") || lower.starts_with("no ") || lower.contains(" no ") {
        COULD_NOT_REPRODUCE
    } else {
        PROVEN
    }
}

pub fn mechanism_from_document(doc: &serde_json::Value) -> &str {
    doc.get("tool")
        .or_else(|| doc.get("probe"))
        .and_then(|v| v.as_str())
        .unwrap_or(UNKNOWN)
}

pub fn excerpt(doc: &serde_json::Value) -> String {
    let text = doc
        .get("verdict")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .unwrap_or_else(|| {
            doc.get("signal")
                .and_then(|s| s.as_bool())
                .map(|s| format!("signal={s}"))
                .unwrap_or_default()
        });
    text.chars().take(EXCERPT_CHARS).collect()
}
