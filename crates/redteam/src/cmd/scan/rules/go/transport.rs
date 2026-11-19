//! Cookies, TLS, hashing and token verification settings.

use super::super::{Rule, Taint};

pub(super) const RULES: &[Rule] = &[
    Rule {
        class: r#"weak_tls"#,
        cwe: r#"CWE-326"#,
        severity: r#"high"#,
        taint: Taint::None,
        probe: r#"headers"#,
        sink: r#"MinVersion:\s*tls\.VersionTLS1[01]\b"#,
        safe: r#""#,
    },
    Rule {
        class: r#"tls_no_verify"#,
        cwe: r#"CWE-295"#,
        severity: r#"high"#,
        taint: Taint::None,
        probe: r#"headers"#,
        sink: r#"InsecureSkipVerify:\s*true"#,
        safe: r#""#,
    },
    Rule {
        class: r#"weak_crypto"#,
        cwe: r#"CWE-327"#,
        severity: r#"medium"#,
        taint: Taint::None,
        probe: r#"timing"#,
        sink: r#"(?:md5|sha1)\.New\(\)"#,
        safe: r#""#,
    },
];
