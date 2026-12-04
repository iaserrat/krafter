//! Rs rules: sources and the two rule
//! tables (flow-required sinks, then line-level findings).

use super::{Family, Lang, Rule, Taint};

pub(super) const LANG: Lang = Lang {
    family: Family::Rs,
    exts: &[r#"rs"#],
    sources: &[
        r#"Query<|Json<|Path<|Form<|web::Query|web::Json|web::Path|axum::extract\.query\(\)|\.body\(\)|\.param\("#,
        r#"env::args|args_os\(\)"#,
    ],
    groups: &[
        CONFIG_RULES,
        TRANSPORT_RULES,
        INTERPRETER_RULES,
        DESTINATION_RULES,
    ],
};

// Debug flags, CORS policy and committed credentials.

const CONFIG_RULES: &[Rule] = &[
    Rule {
        class: r#"cors_misconfig"#,
        cwe: r#"CWE-942"#,
        severity: r#"medium"#,
        taint: Taint::None,
        probe: r#"cors"#,
        sink: r#"CorsLayer::permissive\(\)|allow_origin\(\s*Any|AllowOrigin::any\(\)"#,
        safe: r#""#,
    },
    Rule {
        class: r#"hardcoded_secret"#,
        cwe: r#"CWE-798"#,
        severity: r#"critical"#,
        taint: Taint::None,
        probe: r#"sign"#,
        sink: r#"(?:AKIA[0-9A-Z]{16}|sk_live_[0-9A-Za-z]{10,}|ghp_[0-9A-Za-z]{20,})"#,
        safe: r#""#,
    },
    Rule {
        class: r#"hardcoded_secret"#,
        cwe: r#"CWE-798"#,
        severity: r#"high"#,
        taint: Taint::None,
        probe: r#"sign"#,
        sink: r#"(?:api_key|secret|password|token)\s*[:=]\s*"[A-Za-z0-9_\-/+]{16,}""#,
        safe: r#"env::var|example|placeholder|changeme"#,
    },
];

// Input reaching a resource or peer the application acts on.

const DESTINATION_RULES: &[Rule] = &[
    Rule {
        class: r#"ssrf"#,
        cwe: r#"CWE-918"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"callback"#,
        sink: r#"reqwest::(?:get|post)\(|\.get\(\s*&?[\w.]+\s*\)\s*\.send\(\)"#,
        safe: r#"allowlist|is_allowed_url"#,
    },
    Rule {
        class: r#"open_redirect"#,
        cwe: r#"CWE-601"#,
        severity: r#"medium"#,
        taint: Taint::Required,
        probe: r#"redirect"#,
        sink: r#"Redirect::to\("#,
        safe: r#"allowlist"#,
    },
    Rule {
        class: r#"path_traversal"#,
        cwe: r#"CWE-22"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"traverse"#,
        sink: r#"std::fs::(?:read|read_to_string|File::open)|tokio::fs::(?:read|read_to_string)"#,
        safe: r#"canonicalize|file_name\(""#,
    },
];

// Input reaching an interpreter the application feeds it to.

const INTERPRETER_RULES: &[Rule] = &[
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

// Cookies, TLS, hashing and token verification settings.

const TRANSPORT_RULES: &[Rule] = &[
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
