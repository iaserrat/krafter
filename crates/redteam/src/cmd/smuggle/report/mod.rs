//! The smuggle result document: one row per technique, one verdict for the run.

mod classify;

pub use classify::{classify, classify_pipeline};

use super::args::Args;

pub struct Finding {
    pub technique: String,
    pub smuggle_status: u16,
    pub followup_status: u16,
    pub verdict: &'static str,
    pub evidence: String,
}

pub fn emit(args: &Args, target: &str, findings: &[Finding]) {
    let verdict = if findings.iter().any(|f| f.verdict == "EXPLOITABLE") {
        "SMUGGLING CONFIRMED"
    } else {
        "NO SMUGGLING DETECTED"
    };
    let results: Vec<serde_json::Value> = findings
        .iter()
        .map(|f| {
            serde_json::json!({
                "technique": f.technique,
                "smuggle_status": f.smuggle_status,
                "followup_status": f.followup_status,
                "verdict": f.verdict,
                "evidence": f.evidence,
            })
        })
        .collect();
    super::super::emit(&serde_json::json!({
        "probe": "smuggle",
        "target": target,
        "canary": args.canary_path,
        "verdict": verdict,
        "techniques_probed": findings.len(),
        "exploitable_count": findings.iter().filter(|f| f.verdict == "EXPLOITABLE").count(),
        "results": results,
    }));
}
