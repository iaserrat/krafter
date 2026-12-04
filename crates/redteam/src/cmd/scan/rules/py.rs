//! Py rules: sources and the two rule
//! tables (flow-required sinks, then line-level findings).

use super::{Family, Lang, Rule, Taint};

pub(super) const LANG: Lang = Lang {
    family: Family::Py,
    exts: &[r#"py"#],
    sources: &[
        r#"request\.(?:args|form|json|values|GET|POST|data|files|headers)"#,
        r#"event\[|event\.get\("#,
        r#"flask\.request"#,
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
        sink: r#"debug\s*=\s*True|DEBUG\s*=\s*True"#,
        safe: r#""#,
    },
    Rule {
        class: r#"cors_misconfig"#,
        cwe: r#"CWE-942"#,
        severity: r#"medium"#,
        taint: Taint::None,
        probe: r#"cors"#,
        sink: r#"allow_origins\s*=\s*\[?\s*["']\*["']"#,
        safe: r#""#,
    },
    Rule {
        class: r#"xxe"#,
        cwe: r#"CWE-611"#,
        severity: r#"high"#,
        taint: Taint::None,
        probe: r#"callback"#,
        sink: r#"resolve_entities\s*=\s*True|XMLParser\([^)]*load_dtd\s*=\s*True"#,
        safe: r#""#,
    },
    Rule {
        class: r#"hardcoded_secret"#,
        cwe: r#"CWE-798"#,
        severity: r#"critical"#,
        taint: Taint::None,
        probe: r#"sign"#,
        sink: r#"(?:AKIA[0-9A-Z]{16}|sk_live_[0-9A-Za-z]{10,}|ghp_[0-9A-Za-z]{20,}|AIza[0-9A-Za-z_-]{30,})"#,
        safe: r#""#,
    },
    Rule {
        class: r#"hardcoded_secret"#,
        cwe: r#"CWE-798"#,
        severity: r#"high"#,
        taint: Taint::None,
        probe: r#"sign"#,
        sink: r#"(?:SECRET_KEY|api[_-]?key|secret|password|token)\s*=\s*["'][A-Za-z0-9_\-/+]{16,}["']"#,
        safe: r#"environ|getenv|example|placeholder|changeme|your[_-]"#,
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
        sink: r#"\bopen\("#,
        safe: r#"secure_filename|basename\(|realpath\("#,
    },
    Rule {
        class: r#"ssrf"#,
        cwe: r#"CWE-918"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"callback"#,
        sink: r#"requests\.(?:get|post|put|delete|head)\(|urllib\.request\.urlopen\("#,
        safe: r#"allowlist|is_safe_url"#,
    },
    Rule {
        class: r#"open_redirect"#,
        cwe: r#"CWE-601"#,
        severity: r#"medium"#,
        taint: Taint::Required,
        probe: r#"redirect"#,
        sink: r#"redirect\("#,
        safe: r#"url_has_allowed_hostname|is_safe_url"#,
    },
    Rule {
        class: r#"mass_assignment"#,
        cwe: r#"CWE-915"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"bopla"#,
        sink: r#"\(\s*\*\*\s*request\.(?:json|form|args|data)"#,
        safe: r#""#,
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

// Cookies, TLS, hashing and token verification settings.

const TRANSPORT_RULES: &[Rule] = &[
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
