//! What counts as proof for this probe, and what the baseline rules out.

use super::MARKERS;
use crate::http;

/// Proof: the response carries file content the baseline does not.
pub(super) fn proves(
    outcome: &http::Outcome,
    baseline: &http::Outcome,
    custom: Option<&str>,
) -> Option<String> {
    if !http::is_success(outcome.status) || outcome.error.is_some() {
        return None;
    }
    let markers: Vec<&str> = custom.map(|c| vec![c]).unwrap_or_else(|| MARKERS.to_vec());
    markers.iter().find_map(|marker| {
        let hit = outcome
            .body_raw
            .windows(marker.len())
            .any(|w| w == marker.as_bytes());
        let base = baseline
            .body_raw
            .windows(marker.len())
            .any(|w| w == marker.as_bytes());
        (hit && !base).then(|| (*marker).to_string())
    })
}
