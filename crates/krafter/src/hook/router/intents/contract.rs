//! The contract intent.

use super::Intent;

pub(super) const INTENT: Intent = Intent {
    skill: "krafter:contract",
    verbs: &[
        "breaking",
        "break",
        "backward compat",
        "backwards compat",
        "semver",
        "major bump",
        "minor bump",
        "version bump",
        "what version",
        "downstream",
    ],
    nouns: &[
        "branch", "pr", "diff", "change", "api", "sdk", "crate", "package", "library", "export",
        "function", "field", "type", "endpoint", "schema", "release",
    ],
    reason: "the change may break a caller outside this repository",
};
