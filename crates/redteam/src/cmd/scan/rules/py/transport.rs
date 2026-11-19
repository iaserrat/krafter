//! Cookies, TLS, hashing and token verification settings.

use super::super::{Rule, Taint};

pub(super) const RULES: &[Rule] = &[
    Rule {
        class: r#"insecure_cookie"#,
        cwe: r#"CWE-1004"#,
        severity: r#"medium"#,
        taint: Taint::None,
        probe: r#"headers"#,
        sink: r#"httponly\s*=\s*False|secure\s*=\s*False"#,
        safe: r#""#,
    },
    Rule {
        class: r#"weak_tls"#,
        cwe: r#"CWE-326"#,
        severity: r#"high"#,
        taint: Taint::None,
        probe: r#"headers"#,
        sink: r#"ssl_version\s*=\s*ssl\.PROTOCOL_(?:SSLv\d|TLSv1)\b|PROTOCOL_SSLv3"#,
        safe: r#""#,
    },
    Rule {
        class: r#"jwt_no_verify"#,
        cwe: r#"CWE-347"#,
        severity: r#"critical"#,
        taint: Taint::None,
        probe: r#"jwt"#,
        sink: r#"verify_signature["']?\s*:\s*False|algorithms\s*=\s*\[\s*["']none"#,
        safe: r#""#,
    },
    Rule {
        class: r#"tls_no_verify"#,
        cwe: r#"CWE-295"#,
        severity: r#"high"#,
        taint: Taint::None,
        probe: r#"headers"#,
        sink: r#"verify\s*=\s*False"#,
        safe: r#""#,
    },
    Rule {
        class: r#"weak_crypto"#,
        cwe: r#"CWE-327"#,
        severity: r#"medium"#,
        taint: Taint::None,
        probe: r#"timing"#,
        sink: r#"hashlib\.(?:md5|sha1)\(|DES\.new\(|ARC4\."#,
        safe: r#""#,
    },
    Rule {
        class: r#"insecure_random"#,
        cwe: r#"CWE-338"#,
        severity: r#"medium"#,
        taint: Taint::None,
        probe: r#"sign"#,
        sink: r#"(?:token|secret|nonce|otp|code)\w*\s*=\s*(?:random\.|uuid\.uuid1)"#,
        safe: r#""#,
    },
];
