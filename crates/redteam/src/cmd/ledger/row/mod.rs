//! One ledger row: the finding, how it was classified, and the last evidence.

use serde::{Deserialize, Serialize};

pub const NEEDS_DYNAMIC: &str = "NEEDS-DYNAMIC";
pub const BLOCKED: &str = "BLOCKED";
pub const PROVEN: &str = "PROVEN";
pub const LIKELY: &str = "LIKELY";
pub const COULD_NOT_REPRODUCE: &str = "COULD-NOT-REPRODUCE";
pub const INCONCLUSIVE: &str = "INCONCLUSIVE";
pub const STATIC: &str = "static";
pub const UNKNOWN: &str = "unknown";

const STATUSES: &[&str] = &[
    PROVEN,
    LIKELY,
    COULD_NOT_REPRODUCE,
    INCONCLUSIVE,
    NEEDS_DYNAMIC,
    BLOCKED,
];
const SEVERITIES: &[&str] = &["critical", "high", "medium", "low", "info"];
const GATING_SEVERITIES: &[&str] = &["critical", "high"];
const BLOCK_REASONS: &[&str] = &[
    "no-local-instance",
    "no-non-destructive-proof",
    "user-opted-out",
];
const EXCERPT_CHARS: usize = 200;

#[derive(Serialize, Deserialize, Clone)]
pub struct Row {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub severity: Option<String>,
    pub status: String,
    pub mechanism: String,
    pub excerpt: String,
    pub recorded_ms: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub block_reason: Option<String>,
}

impl Row {
    pub fn new(id: &str) -> Self {
        Self {
            id: id.to_string(),
            class: None,
            severity: None,
            status: NEEDS_DYNAMIC.to_string(),
            mechanism: STATIC.to_string(),
            excerpt: String::new(),
            recorded_ms: crate::cmd::ledger::store::now_ms(),
            block_reason: None,
        }
    }

    pub fn gates(&self) -> bool {
        self.severity
            .as_deref()
            .is_some_and(|s| GATING_SEVERITIES.contains(&s))
    }
}

/// Classifying a finding must not throw away evidence a probe already recorded:
/// status only becomes NEEDS-DYNAMIC when nothing has been proven yet.
pub fn classify(row: &mut Row, class: String, severity: String, status: Option<String>) {
    row.class = Some(class);
    row.severity = Some(severity);
    match status {
        Some(status) => row.status = status,
        None if row.mechanism == STATIC => row.status = NEEDS_DYNAMIC.to_string(),
        None => {}
    }
}

mod class;
mod probes;
mod stop;

pub use class::{excerpt, mechanism_from_document, status_from_document};
pub use probes::{manual, required_probe};
pub use stop::{allowed_reason, validate};
