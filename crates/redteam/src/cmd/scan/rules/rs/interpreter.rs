//! Input reaching an interpreter the application feeds it to.

use super::super::{Rule, Taint};

pub(super) const RULES: &[Rule] = &[
    Rule {
        class: r#"sql_injection"#,
        cwe: r#"CWE-89"#,
        severity: r#"critical"#,
        taint: Taint::Required,
        probe: r#"fuzz"#,
        sink: r#"sqlx::query(?:_as)?\(\s*&?\w|diesel::sql_query\(\s*&?\w"#,
        safe: r#"bind\("#,
    },
    Rule {
        class: r#"command_injection"#,
        cwe: r#"CWE-78"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"fuzz"#,
        sink: r#"Command::new\("#,
        safe: r#""#,
    },
    Rule {
        class: r#"header_injection"#,
        cwe: r#"CWE-113"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"fuzz"#,
        sink: r#"HeaderValue::from_str\(|\.header\(\s*\"[^\"]+\"\s*,\s*&?\w"#,
        safe: r#""#,
    },
    Rule {
        class: r#"ssti"#,
        cwe: r#"CWE-1336"#,
        severity: r#"critical"#,
        taint: Taint::Required,
        probe: r#"ssti"#,
        sink: r#"Tera::one_off\(|render_template\("#,
        safe: r#""#,
    },
];
