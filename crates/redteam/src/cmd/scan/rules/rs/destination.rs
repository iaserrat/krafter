//! Input reaching a resource or peer the application acts on.

use super::super::{Rule, Taint};

pub(super) const RULES: &[Rule] = &[
    Rule {
        class: r#"ssrf"#,
        cwe: r#"CWE-918"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"callback"#,
        sink: r#"reqwest::(?:get|post)\(|\.get\(\s*&?[\w.]+\s*\)\s*\.send\(\)"#,
        safe: r#"allowlist|is_allowed_url"#,
    },
    Rule {
        class: r#"open_redirect"#,
        cwe: r#"CWE-601"#,
        severity: r#"medium"#,
        taint: Taint::Required,
        probe: r#"redirect"#,
        sink: r#"Redirect::to\("#,
        safe: r#"allowlist"#,
    },
    Rule {
        class: r#"path_traversal"#,
        cwe: r#"CWE-22"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"traverse"#,
        sink: r#"std::fs::(?:read|read_to_string|File::open)|tokio::fs::(?:read|read_to_string)"#,
        safe: r#"canonicalize|file_name\(""#,
    },
];
