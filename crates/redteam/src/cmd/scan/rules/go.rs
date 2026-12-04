//! Go rules: sources and the two rule
//! tables (flow-required sinks, then line-level findings).

use super::{Family, Lang, Rule, Taint};

pub(super) const LANG: Lang = Lang {
    family: Family::Go,
    exts: &[r#"go"#],
    sources: &[
        r#"r\.URL\.Query\(\)|r\.FormValue\(|r\.PostFormValue\("#,
        r#"c\.(?:Query|Param|PostForm|Bind|ShouldBind)\(|ctx\.(?:Query|Param)\("#,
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
        class: r#"debug_enabled"#,
        cwe: r#"CWE-489"#,
        severity: r#"low"#,
        taint: Taint::None,
        probe: r#"discover"#,
        sink: r#"gin\.SetMode\(gin\.DebugMode\)"#,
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
        sink: r#"(?:apiKey|secret|password|token)\s*:?=\s*"[A-Za-z0-9_\-/+]{16,}""#,
        safe: r#"os\.Getenv|example|placeholder|changeme"#,
    },
];

// Input reaching a resource or peer the application acts on.

const DESTINATION_RULES: &[Rule] = &[
    Rule {
        class: r#"path_traversal"#,
        cwe: r#"CWE-22"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"traverse"#,
        sink: r#"os\.(?:Open|ReadFile)\(|ioutil\.ReadFile\("#,
        safe: r#"filepath\.Base|filepath\.Clean"#,
    },
    Rule {
        class: r#"ssrf"#,
        cwe: r#"CWE-918"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"callback"#,
        sink: r#"http\.(?:Get|Post|NewRequest)\("#,
        safe: r#"allowlist|isAllowed"#,
    },
    Rule {
        class: r#"open_redirect"#,
        cwe: r#"CWE-601"#,
        severity: r#"medium"#,
        taint: Taint::Required,
        probe: r#"redirect"#,
        sink: r#"http\.Redirect\(|c\.Redirect\("#,
        safe: r#"allowlist|isSafeURL"#,
    },
];

// Input reaching an interpreter the application feeds it to.

const INTERPRETER_RULES: &[Rule] = &[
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

// Cookies, TLS, hashing and token verification settings.

const TRANSPORT_RULES: &[Rule] = &[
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
