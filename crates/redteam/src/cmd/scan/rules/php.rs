//! Php rules: sources and the two rule
//! tables (flow-required sinks, then line-level findings).

use super::{Family, Lang, Rule, Taint};

pub(super) const LANG: Lang = Lang {
    family: Family::Php,
    exts: &[r#"php"#, r#"phtml"#, r#"php5"#],
    sources: &[
        r#"\$_GET|\$_POST|\$_REQUEST|\$_COOKIE|\$_FILES|\$_SERVER"#,
        r#"filter_input\("#,
        r#"php://input"#,
        r#"\$request->|request\(\)|Input::get|get_query_var\("#,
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
        class: r#"xxe"#,
        cwe: r#"CWE-611"#,
        severity: r#"high"#,
        taint: Taint::None,
        probe: r#"callback"#,
        sink: r#"LIBXML_NOENT|libxml_disable_entity_loader\s*\(\s*false"#,
        safe: r#""#,
    },
    Rule {
        class: r#"cors_misconfig"#,
        cwe: r#"CWE-942"#,
        severity: r#"medium"#,
        taint: Taint::None,
        probe: r#"cors"#,
        sink: r#"Access-Control-Allow-Origin:\s*\*|Allow-Origin:\s*['"]?\s*\.\s*\$"#,
        safe: r#""#,
    },
    Rule {
        class: r#"debug_enabled"#,
        cwe: r#"CWE-489"#,
        severity: r#"low"#,
        taint: Taint::None,
        probe: r#"discover"#,
        sink: r#"display_errors\s*=\s*(?:1|On|true)|APP_DEBUG\s*=\s*true|WP_DEBUG['"]?\s*,\s*true"#,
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
        sink: r#"(?:password|secret|api_key|token)\s*=>\s*['"][A-Za-z0-9_\-/+=]{12,}['"]"#,
        safe: r#"env\(|getenv|example|placeholder|changeme"#,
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
        sink: r#"\b(?:include|include_once|require|require_once|file_get_contents|fopen|readfile|unlink)\s*\("#,
        safe: r#"basename\(|realpath\("#,
    },
    Rule {
        class: r#"mass_assignment"#,
        cwe: r#"CWE-915"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"bopla"#,
        sink: r#"\bextract\s*\(\s*\$_|parse_str\s*\("#,
        safe: r#""#,
    },
    Rule {
        class: r#"ssrf"#,
        cwe: r#"CWE-918"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"callback"#,
        sink: r#"\bcurl_init\s*\(|curl_setopt\s*\([^,]+,\s*CURLOPT_URL"#,
        safe: r#"allowlist|is_allowed"#,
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
        sink: r#"(?:mysqli_query|mysqli_multi_query|pg_query|->query|->exec)\s*\("#,
        safe: r#"bind_param|bindValue|->prepare\("#,
    },
    Rule {
        class: r#"command_injection"#,
        cwe: r#"CWE-78"#,
        severity: r#"critical"#,
        taint: Taint::Required,
        probe: r#"fuzz"#,
        sink: r#"\b(?:shell_exec|system|passthru|popen|proc_open|exec|pcntl_exec)\s*\("#,
        safe: r#"escapeshellarg|escapeshellcmd"#,
    },
    Rule {
        class: r#"code_injection"#,
        cwe: r#"CWE-94"#,
        severity: r#"critical"#,
        taint: Taint::Required,
        probe: r#"fuzz"#,
        sink: r#"\b(?:eval|assert|create_function)\s*\(|\bpreg_replace\s*\("#,
        safe: r#"preg_replace_callback"#,
    },
    Rule {
        class: r#"deserialization"#,
        cwe: r#"CWE-502"#,
        severity: r#"critical"#,
        taint: Taint::Optional,
        probe: r#"fuzz"#,
        sink: r#"\bunserialize\s*\("#,
        safe: r#"allowed_classes"#,
    },
    Rule {
        class: r#"header_injection"#,
        cwe: r#"CWE-113"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"fuzz"#,
        sink: r#"\bheader\s*\("#,
        safe: r#"rawurlencode|urlencode"#,
    },
    Rule {
        class: r#"ldap_injection"#,
        cwe: r#"CWE-90"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"fuzz"#,
        sink: r#"ldap_search\s*\(|ldap_list\s*\("#,
        safe: r#"ldap_escape"#,
    },
    Rule {
        class: r#"xpath_injection"#,
        cwe: r#"CWE-643"#,
        severity: r#"high"#,
        taint: Taint::Required,
        probe: r#"fuzz"#,
        sink: r#"->xpath\s*\("#,
        safe: r#"DOMXPath::quote"#,
    },
    Rule {
        class: r#"redos"#,
        cwe: r#"CWE-1333"#,
        severity: r#"medium"#,
        taint: Taint::Optional,
        probe: r#"fuzz"#,
        sink: r#"\([^()\n]{1,40}[+*][^()\n]{0,10}\)[+*?]"#,
        safe: r#""#,
    },
];

// Cookies, TLS, hashing and token verification settings.

const TRANSPORT_RULES: &[Rule] = &[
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
