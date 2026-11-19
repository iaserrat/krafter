//! Candidate construction: one shape for every reason code, anchored on the
//! symbol whose line the report cites.

use super::super::model::{Candidate, Reason};
use crate::surface::Symbol;

pub(super) fn mk(
    reason: Reason,
    anchor: &Symbol,
    path: &str,
    before: Option<String>,
    after: Option<String>,
) -> Candidate {
    Candidate {
        public: true,
        exported_via: None,
        id: String::new(),
        accepted: false,
        path: path.to_string(),
        symbol: anchor.name.clone(),
        kind: anchor.kind.clone(),
        line: anchor.start_line,
        reason,
        semver: reason.semver(),
        breaking: reason.breaking(),
        detail: None,
        from: None,
        to: None,
        suppressed: false,
        before,
        after,
    }
}

/// A removal anchors at the base-side symbol (it has no head-side line).
pub(super) fn at_base(reason: Reason, b: &Symbol, path: &str) -> Candidate {
    mk(reason, b, path, before(b), None)
}

pub(super) fn before(b: &Symbol) -> Option<String> {
    Some(b.signature.clone())
}

pub(super) fn after_sig(a: &Symbol) -> Option<String> {
    Some(a.signature.clone())
}
