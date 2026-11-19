//! The candidate document a report cites: one finding, one evidence bundle.

use super::Reason;
use crate::cmd::assess::detail::Detail;
use serde::Serialize;

/// One reason-coded candidate finding, a self-contained evidence bundle.
#[derive(Serialize, Clone)]
pub struct Candidate {
    /// Reachable from a package entry point, not merely declared `pub`.
    pub public: bool,
    /// The export that makes it reachable (`path:line`), when there is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exported_via: Option<String>,
    /// Stable finding id (see repo::id); survives edits that move code.
    pub id: String,
    /// Recorded in `.krafter/accepted`, so gates and hooks ignore it.
    pub accepted: bool,
    pub path: String,
    pub symbol: String,
    pub kind: String,
    /// Anchor line: head-side for changed/added/restricted, base-side for removed.
    pub line: usize,
    pub reason: Reason,
    pub semver: &'static str,
    pub breaking: bool,
    /// Old and new name, for `RENAMED` candidates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// Why a signature changed, for `SIGNATURE_CHANGED` candidates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<Detail>,
    /// Excluded from the CI gate decision because it matched a `--baseline` entry.
    pub suppressed: bool,
    /// Base-side signature (None when the symbol is newly added).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    /// Head-side signature (None when the symbol was removed).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
}
