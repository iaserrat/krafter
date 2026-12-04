//! Js rules: sources and the two rule
//! tables (flow-required sinks, then line-level findings).

use super::{Family, Lang, Rule, Taint};

pub(super) const LANG: Lang = Lang {
    family: Family::Js,
    exts: &[r#"js"#, r#"jsx"#, r#"ts"#, r#"tsx"#, r#"mjs"#, r#"cjs"#],
    sources: &[
        r#"req\.(?:query|body|params|headers|cookies)"#,
        r#"request\.(?:body|query|params)"#,
        r#"ctx\.request"#,
        r#"event\.(?:body|queryStringParameters)"#,
        r#"searchParams\.get\("#,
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
        sink: r#"origin:\s*(?:true|req\.headers\.origin|["']\*["'])"#,
        safe: r#""#,
    },
    Rule {
        class: r#"debug_enabled"#,
        cwe: r#"CWE-489"#,
        severity: r#"low"#,
        taint: Taint::None,
        sink: r#"DEBUG\s*=\s*true|debug:\s*true"#,
        safe: r#""#,
    },
    Rule {
        class: r#"hardcoded_secret"#,
        cwe: r#"CWE-798"#,
        severity: r#"critical"#,
        taint: Taint::None,
        sink: r#"(?:AKIA[0-9A-Z]{16}|sk_live_[0-9A-Za-z]{10,}|ghp_[0-9A-Za-z]{20,}|xox[baprs]-[0-9A-Za-z-]{10,}|AIza[0-9A-Za-z_-]{30,})"#,
        safe: r#""#,
    },
    Rule {
        class: r#"hardcoded_secret"#,
        cwe: r#"CWE-798"#,
        severity: r#"high"#,
        taint: Taint::None,
        sink: r#"(?:api[_-]?key|secret|password|passwd|token)\s*[:=]\s*["'][A-Za-z0-9_\-/+]{16,}["']"#,
        safe: r#"(?:process\.env|example|placeholder|changeme|xxx|your[_-])"#,
    },
];

// Input reaching a resource or peer the application acts on.

const DESTINATION_RULES: &[Rule] = &[
    Rule {
        class: r#"path_traversal"#,
        cwe: r#"CWE-22"#,
        severity: r#"high"#,
        taint: Taint::Required,
        sink: r#"\b(?:readFile|readFileSync|createReadStream|sendFile)\(|\bres\.download\("#,
        safe: r#"basename\(|path\.resolve\([^)]*__dirname"#,
    },
    Rule {
        class: r#"ssrf"#,
        cwe: r#"CWE-918"#,
        severity: r#"high"#,
        taint: Taint::Required,
        sink: r#"\b(?:fetch|axios\.(?:get|post|request)|https?\.(?:get|request))\("#,
        safe: r#"new URL\([^)]*\)\.host(nam)?e\s*===?"#,
    },
    Rule {
        class: r#"open_redirect"#,
        cwe: r#"CWE-601"#,
        severity: r#"medium"#,
        taint: Taint::Required,
        sink: r#"\bres\.redirect\("#,
        safe: r#"^(?s).*allow|^(?s).*whitelist"#,
    },
    Rule {
        class: r#"mass_assignment"#,
        cwe: r#"CWE-915"#,
        severity: r#"high"#,
        taint: Taint::Required,
        sink: r#"Object\.assign\([^)]*req\.body|\.(?:create|insert|update|save)\(\s*req\.body"#,
        safe: r#"pick\(|allowlist|allowedFields"#,
    },
];

// Input reaching an interpreter the application feeds it to.

const INTERPRETER_RULES: &[Rule] = &[
    Rule {
        class: r#"ldap_injection"#,
        cwe: r#"CWE-90"#,
        severity: r#"high"#,
        taint: Taint::Required,
        sink: r#"(?:client|conn|ldap\w*)\.(?:search|search_s|add|modify)\("#,
        safe: r#"escape_filter_chars|ldap_escape|filterEscape"#,
    },
    Rule {
        class: r#"xpath_injection"#,
        cwe: r#"CWE-643"#,
        severity: r#"high"#,
        taint: Taint::Required,
        sink: r#"xpath\.(?:select|evaluate)\("#,
        safe: r#"escape\w*\(|concat\(|\$[A-Za-z_]\w*"#,
    },
    Rule {
        class: r#"redos"#,
        cwe: r#"CWE-1333"#,
        severity: r#"medium"#,
        taint: Taint::Optional,
        sink: r#"\([^()\n]{1,40}[+*][^()\n]{0,10}\)[+*?]"#,
        safe: r#""#,
    },
    Rule {
        class: r#"header_injection"#,
        cwe: r#"CWE-113"#,
        severity: r#"high"#,
        taint: Taint::Required,
        sink: r#"res\.(?:setHeader|header)\("#,
        safe: r#"encodeURIComponent|sanitizeHeader"#,
    },
    Rule {
        class: r#"sql_injection"#,
        cwe: r#"CWE-89"#,
        severity: r#"critical"#,
        taint: Taint::Required,
        sink: r#"query\(\s*`[^`]*\$\{"#,
        safe: r#"\?\s*[,)]"#,
    },
    Rule {
        class: r#"sql_injection"#,
        cwe: r#"CWE-89"#,
        severity: r#"critical"#,
        taint: Taint::Required,
        sink: r#"(?P<client>\.execute)\(\s*`[^`]*\$\{"#,
        safe: r#"\?\s*[,)]"#,
    },
    Rule {
        class: r#"sql_injection"#,
        cwe: r#"CWE-89"#,
        severity: r#"critical"#,
        taint: Taint::Required,
        sink: r#"query\(\s*["'][^"']*["']\s*\+|\.query\(\s*(?P<reads>[A-Za-z_$][\w$.]*)\s*[,)]"#,
        safe: r#""#,
    },
    Rule {
        class: r#"sql_injection"#,
        cwe: r#"CWE-89"#,
        severity: r#"critical"#,
        taint: Taint::Required,
        sink: r#"(?P<client>\.execute)\(\s*(?:["'][^"']*["']\s*\+|(?P<reads>[A-Za-z_$][\w$.]*)\s*[,)])"#,
        safe: r#""#,
    },
    Rule {
        class: r#"command_injection"#,
        cwe: r#"CWE-78"#,
        severity: r#"critical"#,
        taint: Taint::Required,
        sink: r#"\b(?:exec|execSync|spawnSync)\(|\bspawn\([^,]+,\s*\[[^\]]*[`"'][^`"']*\+"#,
        safe: r#"execFile\(\s*[^,]+,\s*\["#,
    },
    Rule {
        class: r#"code_injection"#,
        cwe: r#"CWE-94"#,
        severity: r#"critical"#,
        taint: Taint::Required,
        sink: r#"\beval\(|new\s+Function\("#,
        safe: r#""#,
    },
    Rule {
        class: r#"xss"#,
        cwe: r#"CWE-79"#,
        severity: r#"high"#,
        taint: Taint::Required,
        sink: r#"dangerouslySetInnerHTML=\{\{\s*__html:\s*(?P<reads>[^{}]+?)\s*\}\}"#,
        safe: r#"\bsanitize\w*\("#,
    },
    Rule {
        class: r#"nosql_injection"#,
        cwe: r#"CWE-943"#,
        severity: r#"high"#,
        taint: Taint::Required,
        sink: r#"\.find\(\s*\{[^}]*\$where|\.find\(\s*req\.(?:query|body)"#,
        safe: r#""#,
    },
    Rule {
        class: r#"prototype_pollution"#,
        cwe: r#"CWE-1321"#,
        severity: r#"high"#,
        taint: Taint::Required,
        sink: r#"(?:merge|assign|extend|defaultsDeep)\([^)]*req\.(?:body|query)"#,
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
        sink: r#"(?:httpOnly|secure)\s*:\s*false"#,
        safe: r#""#,
    },
    Rule {
        class: r#"weak_tls"#,
        cwe: r#"CWE-326"#,
        severity: r#"high"#,
        taint: Taint::None,
        sink: r#"minVersion:\s*["\']TLSv1(?:\.[01])?["\']"#,
        safe: r#""#,
    },
    Rule {
        class: r#"jwt_no_verify"#,
        cwe: r#"CWE-347"#,
        severity: r#"critical"#,
        taint: Taint::None,
        sink: r#"jwt\.decode\([^)]*\)|algorithms:\s*\[\s*["']none|verify:\s*false"#,
        safe: r#""#,
    },
    Rule {
        class: r#"tls_no_verify"#,
        cwe: r#"CWE-295"#,
        severity: r#"high"#,
        taint: Taint::None,
        sink: r#"rejectUnauthorized:\s*false|NODE_TLS_REJECT_UNAUTHORIZED"#,
        safe: r#""#,
    },
    Rule {
        class: r#"weak_crypto"#,
        cwe: r#"CWE-327"#,
        severity: r#"medium"#,
        taint: Taint::None,
        sink: r#"createHash\(\s*["'](?:md5|sha1)["']"#,
        safe: r#""#,
    },
    Rule {
        class: r#"insecure_random"#,
        cwe: r#"CWE-338"#,
        severity: r#"medium"#,
        taint: Taint::None,
        sink: r#"Math\.random\(\)\s*(?:[+;]|\.toString)|(?:token|secret|nonce|otp)\w*\s*=\s*Math\.random"#,
        safe: r#""#,
    },
];
