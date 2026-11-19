//! Input reaching an interpreter the application feeds it to.

use super::super::{Rule, Taint};

pub(super) const RULES: &[Rule] = &[
    Rule {
        class: r#"ldap_injection"#,
        cwe: r#"CWE-90"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"fuzz"#,
        sink: r#"ldap\.NewSearchRequest\(|\.Search\(\s*&ldap\.SearchRequest"#,
        safe: r#"EscapeFilter|ldap_escape"#,
    },
    Rule {
        class: r#"header_injection"#,
        cwe: r#"CWE-113"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"fuzz"#,
        sink: r#"\.Header\(\)\.Set\("#,
        safe: r#"url\.QueryEscape|sanitize"#,
    },
    Rule {
        class: r#"sql_injection"#,
        cwe: r#"CWE-89"#,
        severity: r#"critical"#,
        taint: Taint::Required,
        probe: r#"fuzz"#,
        sink: r#"\.(?:Query|QueryRow|Exec)\(\s*(?:fmt\.Sprintf|"[^"]*"\s*\+)"#,
        safe: r#"\?\s*[,)]|\$\d"#,
    },
    Rule {
        class: r#"command_injection"#,
        cwe: r#"CWE-78"#,
        severity: r#"critical"#,
        taint: Taint::Required,
        probe: r#"fuzz"#,
        sink: r#"exec\.Command\("#,
        safe: r#"exec\.Command\([^,)]*\)"#,
    },
];
