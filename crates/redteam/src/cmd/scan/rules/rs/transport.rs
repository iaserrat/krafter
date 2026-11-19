//! Cookies, TLS, hashing and token verification settings.

use super::super::{Rule, Taint};

pub(super) const RULES: &[Rule] = &[
    Rule {
        class: r#"jwt_no_verify"#,
        cwe: r#"CWE-347"#,
        severity: r#"critical"#,
        taint: Taint::None,
        probe: r#"jwt"#,
        sink: r#"dangerous::insecure_decode|insecure_disable_signature_validation|validate_(?:exp|signature)\s*:\s*false"#,
        safe: r#""#,
    },
    Rule {
        class: r#"tls_no_verify"#,
        cwe: r#"CWE-295"#,
        severity: r#"high"#,
        taint: Taint::None,
        probe: r#"headers"#,
        sink: r#"danger_accept_invalid_certs\(true\)|danger_accept_invalid_hostnames\(true\)"#,
        safe: r#""#,
    },
    Rule {
        class: r#"weak_crypto"#,
        cwe: r#"CWE-327"#,
        severity: r#"medium"#,
        taint: Taint::None,
        probe: r#"timing"#,
        sink: r#"Md5::new\(\)|Sha1::new\(\)|md5::compute"#,
        safe: r#""#,
    },
    Rule {
        class: r#"insecure_random"#,
        cwe: r#"CWE-338"#,
        severity: r#"medium"#,
        taint: Taint::None,
        probe: r#"sign"#,
        sink: r#"(?:token|secret|nonce|otp)\w*\s*=\s*.*(?:rand::random|thread_rng)"#,
        safe: r#""#,
    },
];
