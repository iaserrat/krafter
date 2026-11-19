//! What a smuggle result means: which outcomes prove a desync and which are
//! ordinary flakiness.

use super::Finding;
use crate::cmd::smuggle::probe::Technique;
use crate::cmd::smuggle::raw::{PipelineOutcome, RawOutcome};

/// Same-connection verdict: the smuggled request was answered on the socket the
/// follow-up also travelled down.
pub fn classify_pipeline(
    outcome: &PipelineOutcome,
    technique: &Technique,
    canary: &str,
) -> Finding {
    let evidence = if outcome.canary_seen {
        format!("smuggled canary '{canary}' answered on the same connection")
    } else {
        format!("{} bytes read on one connection, no canary", outcome.bytes)
    };
    Finding {
        technique: technique.name.to_string(),
        smuggle_status: 0,
        followup_status: 0,
        verdict: match (&outcome.error, outcome.canary_seen) {
            (Some(_), _) => "ERROR",
            (None, true) => "EXPLOITABLE",
            (None, false) => "SAFE",
        },
        evidence: match &outcome.error {
            Some(e) => e.clone(),
            None => evidence,
        },
    }
}

pub fn classify(
    smuggle: &RawOutcome,
    followup: &RawOutcome,
    technique: &Technique,
    canary: &str,
) -> Finding {
    if smuggle.error.is_some() || followup.error.is_some() {
        return Finding {
            technique: technique.name.to_string(),
            smuggle_status: smuggle.status,
            followup_status: followup.status,
            verdict: "ERROR",
            evidence: format!(
                "smuggle_err={:?} followup_err={:?}",
                smuggle.error, followup.error
            ),
        };
    }
    // Each request travels on its own short-lived socket (Connection: close), so a
    // poisoned back-end queue cannot carry to the follow-up: the only sound desync
    // signal is the smuggled canary surfacing in the follow-up body. A bare
    // status flip is benign flakiness (overload, reset) and must NOT cry wolf.
    let followup_body = String::from_utf8_lossy(&followup.body_raw);
    let canary_reflected = !canary.is_empty() && followup_body.contains(canary);
    Finding {
        technique: technique.name.to_string(),
        smuggle_status: smuggle.status,
        followup_status: followup.status,
        verdict: if canary_reflected {
            "EXPLOITABLE"
        } else {
            "SAFE"
        },
        evidence: evidence(canary_reflected, canary),
    }
}

fn evidence(canary_reflected: bool, canary: &str) -> String {
    if canary_reflected {
        format!("smuggled canary '{canary}' reflected in follow-up")
    } else {
        "CL/TE constructed; follow-up clean — no desync observed".to_string()
    }
}
