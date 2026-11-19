//! Input reaching a resource or peer the application acts on.

use super::super::{Rule, Taint};

pub(super) const RULES: &[Rule] = &[
    Rule {
        class: r#"path_traversal"#,
        cwe: r#"CWE-22"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"traverse"#,
        sink: r#"\bopen\("#,
        safe: r#"secure_filename|basename\(|realpath\("#,
    },
    Rule {
        class: r#"ssrf"#,
        cwe: r#"CWE-918"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"callback"#,
        sink: r#"requests\.(?:get|post|put|delete|head)\(|urllib\.request\.urlopen\("#,
        safe: r#"allowlist|is_safe_url"#,
    },
    Rule {
        class: r#"open_redirect"#,
        cwe: r#"CWE-601"#,
        severity: r#"medium"#,
        taint: Taint::Required,
        probe: r#"redirect"#,
        sink: r#"redirect\("#,
        safe: r#"url_has_allowed_hostname|is_safe_url"#,
    },
    Rule {
        class: r#"mass_assignment"#,
        cwe: r#"CWE-915"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"bopla"#,
        sink: r#"\(\s*\*\*\s*request\.(?:json|form|args|data)"#,
        safe: r#""#,
    },
];
