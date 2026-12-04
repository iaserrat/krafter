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

const SEVERITIES: &[&str] = &["critical", "high", "medium", "low", "info"];
const GATING_SEVERITIES: &[&str] = &["critical", "high"];
const BLOCK_REASONS: &[&str] = &[
    "no-local-instance",
    "no-non-destructive-proof",
    "user-opted-out",
    "manual-only",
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
            recorded_ms: crate::cmd::ledger::now_ms(),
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

// What a probe's result document means for the ledger row it names.

/// A probe's conclusion: the ledger status its oracle decided, and the sentence for people.
pub struct Verdict {
    pub status: &'static str,
    pub text: String,
}

impl Verdict {
    pub fn new(status: &'static str, text: impl Into<String>) -> Self {
        Self {
            status,
            text: text.into(),
        }
    }
}

/// The statuses a probe may report. Its own oracle decides; the ledger only reads it.
pub const PROBE_STATUSES: &[&str] = &[PROVEN, LIKELY, COULD_NOT_REPRODUCE, INCONCLUSIVE];

/// A probe document's `status`. Anything missing or unknown is INCONCLUSIVE:
/// the ledger fails closed, never open.
pub fn status_from_document(doc: &serde_json::Value) -> &'static str {
    let status = doc
        .get("status")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    PROBE_STATUSES
        .iter()
        .find(|s| **s == status)
        .copied()
        .unwrap_or(INCONCLUSIVE)
}

/// A row holding its class probe's verdict keeps it against a run that proves less:
/// another probe's result, or an INCONCLUSIVE run (a down target is not new evidence).
/// The class probe's own terminal verdict replaces it, so a verified fix is recorded.
pub fn keeps_evidence(row: &Row, status: &str, mechanism: &str) -> bool {
    let Some(class) = row.class.as_deref().and_then(crate::cmd::attack::lookup) else {
        return false;
    };
    row.mechanism == class.probe && (mechanism != class.probe || status == INCONCLUSIVE)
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
        .or_else(|| doc.get("note"))
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    text.chars().take(EXCERPT_CHARS).collect()
}

/// `ledger add` records the white-box phase. It may leave a finding NEEDS-DYNAMIC,
/// the default, but it may not assert a probe status: PROVEN and the rest come
/// only from a probe's own result, never from a hand-written row.
pub fn validate_add(class: &str, severity: &str, status: Option<&str>) -> anyhow::Result<()> {
    if !SEVERITIES.contains(&severity) {
        anyhow::bail!(
            "unknown severity '{severity}' (use {})",
            SEVERITIES.join("|")
        );
    }
    // An unknown class has no probe and no manual step, so its row could never close.
    if crate::cmd::attack::lookup(class).is_none() {
        let names: Vec<&str> = crate::cmd::attack::TABLE.iter().map(|c| c.name).collect();
        anyhow::bail!("unknown class '{class}' (use {})", names.join("|"));
    }
    match status {
        None | Some(NEEDS_DYNAMIC) => Ok(()),
        Some(PROVEN) | Some(LIKELY) | Some(COULD_NOT_REPRODUCE) | Some(INCONCLUSIVE) => {
            anyhow::bail!(
                "a finding cannot be added as {}: a probe records that, not `ledger add`",
                status.unwrap()
            )
        }
        Some(other) => anyhow::bail!("unknown status '{other}' (add leaves it {NEEDS_DYNAMIC})"),
    }
}

pub fn allowed_reason(reason: &str) -> anyhow::Result<()> {
    if BLOCK_REASONS.contains(&reason) {
        return Ok(());
    }
    anyhow::bail!(
        "reason '{reason}' is not legitimate (use {})",
        BLOCK_REASONS.join("|")
    );
}
