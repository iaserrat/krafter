//! Debug flags, CORS policy and committed credentials.

use super::super::{Rule, Taint};

pub(super) const RULES: &[Rule] = &[
    Rule {
        class: r#"debug_enabled"#,
        cwe: r#"CWE-489"#,
        severity: r#"low"#,
        taint: Taint::None,
        probe: r#"discover"#,
        sink: r#"debug\s*=\s*True|DEBUG\s*=\s*True"#,
        safe: r#""#,
    },
    Rule {
        class: r#"cors_misconfig"#,
        cwe: r#"CWE-942"#,
        severity: r#"medium"#,
        taint: Taint::None,
        probe: r#"cors"#,
        sink: r#"allow_origins\s*=\s*\[?\s*["']\*["']"#,
        safe: r#""#,
    },
    Rule {
        class: r#"xxe"#,
        cwe: r#"CWE-611"#,
        severity: r#"high"#,
        taint: Taint::None,
        probe: r#"callback"#,
        sink: r#"resolve_entities\s*=\s*True|XMLParser\([^)]*load_dtd\s*=\s*True"#,
        safe: r#""#,
    },
    Rule {
        class: r#"hardcoded_secret"#,
        cwe: r#"CWE-798"#,
        severity: r#"critical"#,
        taint: Taint::None,
        probe: r#"sign"#,
        sink: r#"(?:AKIA[0-9A-Z]{16}|sk_live_[0-9A-Za-z]{10,}|ghp_[0-9A-Za-z]{20,}|AIza[0-9A-Za-z_-]{30,})"#,
        safe: r#""#,
    },
    Rule {
        class: r#"hardcoded_secret"#,
        cwe: r#"CWE-798"#,
        severity: r#"high"#,
        taint: Taint::None,
        probe: r#"sign"#,
        sink: r#"(?:SECRET_KEY|api[_-]?key|secret|password|token)\s*=\s*["'][A-Za-z0-9_\-/+]{16,}["']"#,
        safe: r#"environ|getenv|example|placeholder|changeme|your[_-]"#,
    },
];
