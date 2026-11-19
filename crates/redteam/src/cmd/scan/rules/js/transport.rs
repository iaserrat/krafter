//! Cookies, TLS, hashing and token verification settings.

use super::super::{Rule, Taint};

pub(super) const RULES: &[Rule] = &[
    Rule {
        class: r#"insecure_cookie"#,
        cwe: r#"CWE-1004"#,
        severity: r#"medium"#,
        taint: Taint::None,
        probe: r#"headers"#,
        sink: r#"(?:httpOnly|secure)\s*:\s*false"#,
        safe: r#""#,
    },
    Rule {
        class: r#"weak_tls"#,
        cwe: r#"CWE-326"#,
        severity: r#"high"#,
        taint: Taint::None,
        probe: r#"headers"#,
        sink: r#"minVersion:\s*["\']TLSv1(?:\.[01])?["\']"#,
        safe: r#""#,
    },
    Rule {
        class: r#"jwt_no_verify"#,
        cwe: r#"CWE-347"#,
        severity: r#"critical"#,
        taint: Taint::None,
        probe: r#"jwt"#,
        sink: r#"jwt\.decode\([^)]*\)|algorithms:\s*\[\s*["']none|verify:\s*false"#,
        safe: r#""#,
    },
    Rule {
        class: r#"tls_no_verify"#,
        cwe: r#"CWE-295"#,
        severity: r#"high"#,
        taint: Taint::None,
        probe: r#"headers"#,
        sink: r#"rejectUnauthorized:\s*false|NODE_TLS_REJECT_UNAUTHORIZED"#,
        safe: r#""#,
    },
    Rule {
        class: r#"weak_crypto"#,
        cwe: r#"CWE-327"#,
        severity: r#"medium"#,
        taint: Taint::None,
        probe: r#"timing"#,
        sink: r#"createHash\(\s*["'](?:md5|sha1)["']"#,
        safe: r#""#,
    },
    Rule {
        class: r#"insecure_random"#,
        cwe: r#"CWE-338"#,
        severity: r#"medium"#,
        taint: Taint::None,
        probe: r#"sign"#,
        sink: r#"Math\.random\(\)\s*(?:[+;]|\.toString)|(?:token|secret|nonce|otp)\w*\s*=\s*Math\.random"#,
        safe: r#""#,
    },
];
