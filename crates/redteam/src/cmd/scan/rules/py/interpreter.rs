//! Input reaching an interpreter the application feeds it to.

use super::super::{Rule, Taint};

pub(super) const RULES: &[Rule] = &[
    Rule {
        class: r#"ldap_injection"#,
        cwe: r#"CWE-90"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"fuzz"#,
        sink: r#"\.search_s\(|ldap\.initialize\("#,
        safe: r#"escape_filter_chars|ldap_escape"#,
    },
    Rule {
        class: r#"xpath_injection"#,
        cwe: r#"CWE-643"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"fuzz"#,
        sink: r#"\.xpath\("#,
        safe: r#"escape\w*\(|\$[A-Za-z_]\w*"#,
    },
    Rule {
        class: r#"sql_injection"#,
        cwe: r#"CWE-89"#,
        severity: r#"critical"#,
        taint: Taint::Required,
        probe: r#"fuzz"#,
        sink: r#"\.(?:execute|executemany)\(\s*f["']|\.(?:execute|executemany)\(\s*["'][^"']*["']\s*(?:%|\+)"#,
        safe: r#"%s\s*["']\s*,|execute\([^)]*\?\s*["']\s*,|\$\d"#,
    },
    Rule {
        class: r#"command_injection"#,
        cwe: r#"CWE-78"#,
        severity: r#"critical"#,
        taint: Taint::Required,
        probe: r#"fuzz"#,
        sink: r#"os\.(?:system|popen)\(|subprocess\.(?:run|call|Popen|check_output|check_call)\("#,
        safe: r#"shell\s*=\s*False|\[\s*["'][a-z]+["']\s*,"#,
    },
    Rule {
        class: r#"code_injection"#,
        cwe: r#"CWE-94"#,
        severity: r#"critical"#,
        taint: Taint::Required,
        probe: r#"fuzz"#,
        sink: r#"\beval\(|\bexec\("#,
        safe: r#""#,
    },
    Rule {
        class: r#"deserialization"#,
        cwe: r#"CWE-502"#,
        severity: r#"critical"#,
        taint: Taint::Optional,
        probe: r#"fuzz"#,
        sink: r#"pickle\.loads?\(|marshal\.loads\(|yaml\.load\("#,
        safe: r#"SafeLoader|Safe\(|json\.loads"#,
    },
    Rule {
        class: r#"ssti"#,
        cwe: r#"CWE-1336"#,
        severity: r#"critical"#,
        taint: Taint::Required,
        probe: r#"ssti"#,
        sink: r#"render_template_string\(|Template\([^)]*\)\.render\("#,
        safe: r#""#,
    },
];
