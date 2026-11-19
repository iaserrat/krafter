//! Debug flags, CORS policy and committed credentials.

use super::super::{Rule, Taint};

pub(super) const RULES: &[Rule] = &[
    Rule {
        class: r#"xxe"#,
        cwe: r#"CWE-611"#,
        severity: r#"high"#,
        taint: Taint::None,
        probe: r#"callback"#,
        sink: r#"LIBXML_NOENT|libxml_disable_entity_loader\s*\(\s*false"#,
        safe: r#""#,
    },
    Rule {
        class: r#"cors_misconfig"#,
        cwe: r#"CWE-942"#,
        severity: r#"medium"#,
        taint: Taint::None,
        probe: r#"cors"#,
        sink: r#"Access-Control-Allow-Origin:\s*\*|Allow-Origin:\s*['"]?\s*\.\s*\$"#,
        safe: r#""#,
    },
    Rule {
        class: r#"debug_enabled"#,
        cwe: r#"CWE-489"#,
        severity: r#"low"#,
        taint: Taint::None,
        probe: r#"discover"#,
        sink: r#"display_errors\s*=\s*(?:1|On|true)|APP_DEBUG\s*=\s*true|WP_DEBUG['"]?\s*,\s*true"#,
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
        sink: r#"(?:password|secret|api_key|token)\s*=>\s*['"][A-Za-z0-9_\-/+=]{12,}['"]"#,
        safe: r#"env\(|getenv|example|placeholder|changeme"#,
    },
];
