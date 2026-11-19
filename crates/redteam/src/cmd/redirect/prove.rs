//! What counts as proof for this probe, and what the baseline rules out.

use super::{CANARY_HOST, CANARY_PATH};
use crate::http;

/// Proof: the Location header points at the canary host, and the baseline
/// redirect does not. A 3xx to a relative path proves nothing.
pub(super) fn proves(outcome: &http::Outcome, baseline: &http::Outcome) -> Option<String> {
    let location = outcome.location.as_deref()?;
    if !location.contains(CANARY_HOST) || !location.contains(CANARY_PATH) {
        return None;
    }
    if baseline
        .location
        .as_deref()
        .is_some_and(|b| b.contains(CANARY_HOST))
    {
        return None;
    }
    Some(format!("Location: {location}"))
}
