//! The quality intent.

use super::Intent;

pub(super) const INTENT: Intent = Intent {
    skill: "krafter:quality",
    verbs: &[
        "more complex",
        "complexity",
        "worse",
        "maintainab",
        "duplicat",
        "copy-paste",
        "copy paste",
        "copied",
        "tangled",
        "risky",
        "riskiest",
        "hotspot",
        "regression",
        "forgot to update",
        "forget to update",
    ],
    nouns: &[
        "branch", "pr", "diff", "change", "code", "function", "file", "module", "service",
        "commit", "logic",
    ],
    reason: "the change needs a maintainability measurement",
};
