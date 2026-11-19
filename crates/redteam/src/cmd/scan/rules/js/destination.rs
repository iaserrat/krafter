//! Input reaching a resource or peer the application acts on.

use super::super::{Rule, Taint};

pub(super) const RULES: &[Rule] = &[
    Rule {
        class: r#"path_traversal"#,
        cwe: r#"CWE-22"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"traverse"#,
        sink: r#"\b(?:readFile|readFileSync|createReadStream|sendFile)\(|\bres\.download\("#,
        safe: r#"basename\(|path\.resolve\([^)]*__dirname"#,
    },
    Rule {
        class: r#"ssrf"#,
        cwe: r#"CWE-918"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"callback"#,
        sink: r#"\b(?:fetch|axios\.(?:get|post|request)|https?\.(?:get|request))\("#,
        safe: r#"new URL\([^)]*\)\.host(nam)?e\s*===?"#,
    },
    Rule {
        class: r#"open_redirect"#,
        cwe: r#"CWE-601"#,
        severity: r#"medium"#,
        taint: Taint::Required,
        probe: r#"redirect"#,
        sink: r#"\bres\.redirect\("#,
        safe: r#"^(?s).*allow|^(?s).*whitelist"#,
    },
    Rule {
        class: r#"mass_assignment"#,
        cwe: r#"CWE-915"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"bopla"#,
        sink: r#"Object\.assign\([^)]*req\.body|\.(?:create|insert|update|save)\(\s*req\.body"#,
        safe: r#"pick\(|allowlist|allowedFields"#,
    },
];
