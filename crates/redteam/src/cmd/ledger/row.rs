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

// Which probe each class must be proven with, and which classes no probe can
// prove at all.

/// Classes no probe can prove, with the step that can. A manual step is an
/// instruction in the plan, never a ledger gate.
pub fn manual(class: &str) -> Option<&'static str> {
    Some(match class.to_ascii_lowercase().as_str() {
        "weak_tls" => {
            "# prove the TLS version with the handshake: openssl s_client -connect <HOST>:<PORT> -tls1"
        }
        "weak_crypto" => {
            "# prove a broken hash by cracking the artifact, not by a probe: hashcat -m 0 <HASH> <WORDLIST>"
        }
        "hardcoded_secret" => {
            "# prove a leaked secret by using it against the service that issued it; record the response"
        }
        "insecure_random" => {
            "# prove predictability: collect <SAMPLE> outputs from one seed, predict the next, record both"
        }
        "host_header" | "hostheader" => {
            "# prove reflection: curl -H 'Host: rtk-canary.invalid' <URL>; record the canary in the body or Location"
        }
        _ => return None,
    })
}

/// The probe each class must be proven with, from references/probes.md.
pub fn required_probe(class: &str) -> Option<&'static str> {
    Some(match class.to_ascii_lowercase().as_str() {
        "idor"
        | "bola"
        | "data-exposure"
        | "nosql_injection"
        | "prototype_pollution"
        | "bola_read" => "sweep",
        "sql_injection" | "command_injection" | "code_injection" | "deserialization" => "fuzz",
        "ssti" => "fuzz",
        "debug_enabled" => "discover",
        "insecure_cookie" | "tls_no_verify" => "headers",
        // No HTTP probe proves these: the handshake, a crack, or use of the
        // secret does. `manual` names the step; they never gate the ledger.
        "weak_tls" | "weak_crypto" | "hardcoded_secret" | "insecure_random" | "host_header"
        | "hostheader" => return None,
        "redos" | "header_injection" | "ldap_injection" | "xpath_injection" => "fuzz",
        "path_traversal" | "lfi" => "fuzz",
        "open_redirect" => "redirect",
        "jwt_no_verify" => "jwt",
        "cors_misconfig" => "cors",
        "xxe" | "ssrf" => "callback",
        "mass-assignment" | "mass_assignment" | "bopla" => "bopla",
        "jwt" | "broken-auth" => "jwt",
        "cors" => "cors",
        "graphql" | "gql" => "gql",
        "race" | "business-flow" => "race",
        "timing" | "enumeration" => "timing",
        "smuggling" | "smuggle" => "smuggle",
        "headers" | "misconfiguration" => "headers",
        "discovery" => "discover",
        "injection" => "fuzz",
        "webhooks" => "sign",
        "function-level-authz" => "matrix",
        _ => return None,
    })
}

// What `ledger add` and `ledger block` accept: known severities and statuses,
// and the only honest reasons to stop chasing a finding.

pub fn validate(class: &str, severity: &str, status: &str) -> anyhow::Result<()> {
    if !SEVERITIES.contains(&severity) {
        anyhow::bail!(
            "unknown severity '{severity}' (use {})",
            SEVERITIES.join("|")
        );
    }
    if !STATUSES.contains(&status) {
        anyhow::bail!("unknown status '{status}' (use {})", STATUSES.join("|"));
    }
    if class.trim().is_empty() {
        anyhow::bail!("--class must name the attack class");
    }
    Ok(())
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
