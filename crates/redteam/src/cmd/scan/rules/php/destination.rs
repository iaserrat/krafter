//! Input reaching a resource or peer the application acts on.

use super::super::{Rule, Taint};

pub(super) const RULES: &[Rule] = &[
    Rule {
        class: r#"path_traversal"#,
        cwe: r#"CWE-22"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"traverse"#,
        sink: r#"\b(?:include|include_once|require|require_once|file_get_contents|fopen|readfile|unlink)\s*\("#,
        safe: r#"basename\(|realpath\("#,
    },
    Rule {
        class: r#"mass_assignment"#,
        cwe: r#"CWE-915"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"bopla"#,
        sink: r#"\bextract\s*\(\s*\$_|parse_str\s*\("#,
        safe: r#""#,
    },
    Rule {
        class: r#"ssrf"#,
        cwe: r#"CWE-918"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"callback"#,
        sink: r#"\bcurl_init\s*\(|curl_setopt\s*\([^,]+,\s*CURLOPT_URL"#,
        safe: r#"allowlist|is_allowed"#,
    },
];
