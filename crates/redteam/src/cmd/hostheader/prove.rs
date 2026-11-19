//! What counts as proof for this probe, and what the baseline rules out.

use super::CANARY_HOST;
use crate::http;

/// Proof: the canary host is echoed into the body or into a redirect, and the
/// ordinary request does not contain it.
pub(super) fn proves(outcome: &http::Outcome, baseline: &http::Outcome) -> Option<&'static str> {
    let in_location = outcome
        .location
        .as_deref()
        .is_some_and(|l| l.contains(CANARY_HOST));
    let in_body = outcome
        .body_raw
        .windows(CANARY_HOST.len())
        .any(|w| w == CANARY_HOST.as_bytes());
    let base_has = baseline
        .body_raw
        .windows(CANARY_HOST.len())
        .any(|w| w == CANARY_HOST.as_bytes())
        || baseline
            .location
            .as_deref()
            .is_some_and(|l| l.contains(CANARY_HOST));
    if base_has {
        return None;
    }
    match (in_location, in_body) {
        (true, _) => Some("location"),
        (_, true) => Some("body"),
        _ => None,
    }
}
