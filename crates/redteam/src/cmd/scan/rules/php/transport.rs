//! Cookies, TLS, hashing and token verification settings.

use super::super::{Rule, Taint};

pub(super) const RULES: &[Rule] = &[
    Rule {
        class: r#"tls_no_verify"#,
        cwe: r#"CWE-295"#,
        severity: r#"high"#,
        taint: Taint::None,
        probe: r#"headers"#,
        sink: r#"CURLOPT_SSL_VERIFYPEER\s*,\s*(?:false|0)|CURLOPT_SSL_VERIFYHOST\s*,\s*0"#,
        safe: r#""#,
    },
    Rule {
        class: r#"weak_crypto"#,
        cwe: r#"CWE-327"#,
        severity: r#"medium"#,
        taint: Taint::None,
        probe: r#"timing"#,
        sink: r#"(?:md5|sha1)\s*\(\s*\$(?:password|pass|pwd|secret)\w*\s*\)|\$(?:password|pass|pwd|secret|token|hash)\w*\s*=\s*(?:md5|sha1)\s*\("#,
        safe: r#"password_hash|hash_equals"#,
    },
    Rule {
        class: r#"insecure_random"#,
        cwe: r#"CWE-338"#,
        severity: r#"medium"#,
        taint: Taint::None,
        probe: r#"sign"#,
        sink: r#"\$(?:token|secret|nonce|otp|code)\w*\s*=\s*(?:rand|mt_rand|uniqid|array_rand)\s*\("#,
        safe: r#"random_bytes|random_int"#,
    },
    Rule {
        class: r#"jwt_no_verify"#,
        cwe: r#"CWE-347"#,
        severity: r#"critical"#,
        taint: Taint::None,
        probe: r#"jwt"#,
        sink: r#"['"]algorithms['"]\s*=>\s*\[\s*['"]none|JWT::decode\(\s*[^,]+,\s*null"#,
        safe: r#""#,
    },
    Rule {
        class: r#"insecure_cookie"#,
        cwe: r#"CWE-1004"#,
        severity: r#"medium"#,
        taint: Taint::None,
        probe: r#"headers"#,
        sink: r#"httponly['"]?\s*=>\s*false|http_only['"]?\s*=>\s*false"#,
        safe: r#""#,
    },
];
