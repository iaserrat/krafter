//! The check intent.

use super::Intent;

pub(super) const INTENT: Intent = Intent {
    skill: "krafter:check",
    verbs: &[
        "ready to merge",
        "ready to ship",
        "good to merge",
        "safe to merge",
        "before i push",
        "before i merge",
        "before i open",
        "pre-merge",
        "pre merge",
        "final check",
        "sanity check",
        "ship it",
        "can we release",
    ],
    nouns: &[],
    reason: "one pre-merge verdict covers all three checks",
};
