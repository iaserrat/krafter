//! Input reaching a resource or peer the application acts on.

use super::super::{Rule, Taint};

pub(super) const RULES: &[Rule] = &[
    Rule {
        class: r#"path_traversal"#,
        cwe: r#"CWE-22"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"traverse"#,
        sink: r#"os\.(?:Open|ReadFile)\(|ioutil\.ReadFile\("#,
        safe: r#"filepath\.Base|filepath\.Clean"#,
    },
    Rule {
        class: r#"ssrf"#,
        cwe: r#"CWE-918"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"callback"#,
        sink: r#"http\.(?:Get|Post|NewRequest)\("#,
        safe: r#"allowlist|isAllowed"#,
    },
    Rule {
        class: r#"open_redirect"#,
        cwe: r#"CWE-601"#,
        severity: r#"medium"#,
        taint: Taint::Required,
        probe: r#"redirect"#,
        sink: r#"http\.Redirect\(|c\.Redirect\("#,
        safe: r#"allowlist|isSafeURL"#,
    },
];
