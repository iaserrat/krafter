//! Debug flags, CORS policy and committed credentials.

use super::super::{Rule, Taint};

pub(super) const RULES: &[Rule] = &[
    Rule {
        class: r#"cors_misconfig"#,
        cwe: r#"CWE-942"#,
        severity: r#"medium"#,
        taint: Taint::None,
        probe: r#"cors"#,
        sink: r#"origin:\s*(?:true|req\.headers\.origin|["']\*["'])"#,
        safe: r#""#,
    },
    Rule {
        class: r#"debug_enabled"#,
        cwe: r#"CWE-489"#,
        severity: r#"low"#,
        taint: Taint::None,
        probe: r#"discover"#,
        sink: r#"DEBUG\s*=\s*true|debug:\s*true"#,
        safe: r#""#,
    },
    Rule {
        class: r#"hardcoded_secret"#,
        cwe: r#"CWE-798"#,
        severity: r#"critical"#,
        taint: Taint::None,
        probe: r#"sign"#,
        sink: r#"(?:AKIA[0-9A-Z]{16}|sk_live_[0-9A-Za-z]{10,}|ghp_[0-9A-Za-z]{20,}|xox[baprs]-[0-9A-Za-z-]{10,}|AIza[0-9A-Za-z_-]{30,})"#,
        safe: r#""#,
    },
    Rule {
        class: r#"hardcoded_secret"#,
        cwe: r#"CWE-798"#,
        severity: r#"high"#,
        taint: Taint::None,
        probe: r#"sign"#,
        sink: r#"(?:api[_-]?key|secret|password|passwd|token)\s*[:=]\s*["'][A-Za-z0-9_\-/+]{16,}["']"#,
        safe: r#"(?:process\.env|example|placeholder|changeme|xxx|your[_-])"#,
    },
];
