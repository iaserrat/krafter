pub mod bopla;
pub mod callback;
pub mod cors;
pub mod cov;
pub mod discover;
pub(crate) mod exts;
pub mod fuzz;
pub mod gql;
pub mod headers;
pub mod identities;

pub mod hostheader;
pub mod jwt;
pub mod ledger;
pub mod matrix;
pub mod mut_engine;
pub mod observe;
pub mod params;
mod payloads;
pub mod plan;
pub mod race;
pub mod recon;
pub mod redirect;
pub mod scan;
pub mod sign;
pub mod smuggle;
mod spec;
pub mod ssti;
pub mod sweep;
pub mod timing;
pub mod trace;
pub mod traverse;
pub mod triage;
pub mod up;

pub use spec::base_spec;

/// Build a base RequestSpec shared by the request-sending subcommands from
/// common flags, resolving the URL against the configured base and applying the
// remove_me_hackyhack: one probe per process, and the ledger row needs the
// document `emit` already holds. Ceiling: two emits in one run record twice.
// Upgrade: return the document from `run` and record it in `dispatch`.
static FINDING: std::sync::OnceLock<std::sync::Mutex<Option<String>>> = std::sync::OnceLock::new();

pub fn set_finding(id: Option<String>) {
    if let Ok(mut slot) = FINDING.get_or_init(|| std::sync::Mutex::new(None)).lock() {
        *slot = id;
    }
}

fn finding() -> Option<String> {
    FINDING
        .get_or_init(|| std::sync::Mutex::new(None))
        .lock()
        .ok()
        .and_then(|slot| slot.clone())
}

/// Emit the final result document to stdout, tagged with its schema name.
pub fn emit(v: &serde_json::Value) {
    let name = v
        .get("tool")
        .or_else(|| v.get("probe"))
        .and_then(|n| n.as_str())
        .unwrap_or("unknown");
    let mut doc = v.clone();
    if let Some(obj) = doc.as_object_mut() {
        obj.insert(
            "schema".into(),
            serde_json::Value::String(format!("krafter.red-team.{name}/v1")),
        );
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&doc).unwrap_or_else(|_| doc.to_string())
    );
    record(&doc);
}

/// A probe result with a finding id becomes a ledger row. Never fatal: the
/// probe's output is already on stdout.
fn record(doc: &serde_json::Value) {
    let (Some(id), true) = (
        finding(),
        doc.get("verdict").is_some() || doc.get("signal").is_some(),
    ) else {
        return;
    };
    if let Err(e) = ledger::record_probe(&id, doc) {
        eprintln!("krafter: warning: ledger: {e}");
    }
}
