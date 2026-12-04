//! Code-level vulnerability patterns. Each rule names a sink, the dynamic probe
//! that can confirm it, and its CWE. A sink with no reachable input is not a
//! finding: the sink rules require a tainted argument (see `taint.rs`).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Taint {
    Required,
    Optional,
    None,
}

/// The sink capture group naming the text the sink interprets.
pub const READS: &str = "reads";
/// The sink capture group naming the call's receiver: a framework request context is no sink.
pub const RECEIVER: &str = "receiver";
/// The sink capture group marking a call that is SQL only in a file importing a SQL client.
pub const CLIENT: &str = "client";
/// A JS import or require of a SQL client library.
pub const SQL_CLIENT_IMPORT: &str = r#"\b(?:require\(|import\(?|from)\s*["'](?:pg|mysql2?(?:/promise)?|knex|sequelize|better-sqlite3|sqlite3|oracledb|mssql|tedious|postgres|@databases/[\w-]+)["']"#;

pub struct Rule {
    pub class: &'static str,
    pub cwe: &'static str,
    pub severity: &'static str,
    /// Matches the dangerous call. A `(?P<reads>..)` group narrows the taint check to the
    /// argument the sink interprets; without it the whole statement is checked.
    pub sink: &'static str,
    /// A match on the same statement clears the finding (parameterisation,
    /// argument-array form, an allowlist call). Empty: no clearing pattern.
    pub safe: &'static str,
    pub taint: Taint,
}

/// How input is bound to a name in this language: the step before any assignment.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Family {
    Js,
    Py,
    Go,
    Rs,
    Php,
}

pub struct Lang {
    pub family: Family,
    pub exts: &'static [&'static str],
    /// Request-input patterns: a variable assigned from one of these is tainted.
    pub sources: &'static [&'static str],
    /// Rules grouped by what the finding needs: a reachable source, or the line
    /// alone. The order inside a group is the order they are reported in.
    pub groups: &'static [&'static [Rule]],
}

impl Lang {
    pub fn rules(&self) -> impl Iterator<Item = &'static Rule> + '_ {
        self.groups.iter().flat_map(|group| group.iter())
    }
}

mod go;
mod js;
mod php;
mod py;
mod rs;

/// Every language the static rules read: one table per language file.
pub const LANGS: &[Lang] = &[js::LANG, py::LANG, rs::LANG, go::LANG, php::LANG];

pub fn lang_for(path: &str) -> Option<&'static Lang> {
    let ext = path.rsplit('.').next()?;
    LANGS.iter().find(|l| l.exts.contains(&ext))
}

// The plain-language sentence an evidence line uses for each class.

/// CWE to plain language, for the evidence line.
pub fn describe(class: &str) -> &'static str {
    match class {
        "sql_injection" => "user input reaches a query string instead of a bound parameter",
        "command_injection" => "user input reaches a shell command",
        "code_injection" => "user input is evaluated as code",
        "xss" => "user input is rendered as HTML",
        "path_traversal" => "user input reaches a filesystem path",
        "ssrf" => "user input reaches an outbound request",
        "open_redirect" => "user input reaches a redirect target",
        "nosql_injection" => "user input reaches a query operator",
        "mass_assignment" => "request body fields are written without an allowlist",
        "prototype_pollution" => "request body is merged into an object graph",
        "deserialization" => "untrusted bytes are deserialized by an unsafe loader",
        "ssti" => "user input is compiled as a template",
        "xxe" => "XML parsing resolves external entities",
        "jwt_no_verify" => "JWT signature verification is disabled",
        "tls_no_verify" => "TLS certificate verification is disabled",
        "weak_crypto" => "a broken hash or cipher is used",
        "insecure_random" => "a secret is derived from a non-cryptographic RNG",
        "cors_misconfig" => "CORS accepts any origin",
        "debug_enabled" => "debug mode is enabled in application code",
        "hardcoded_secret" => "a credential is committed in source",
        _ => "dangerous pattern",
    }
}

// Paths the static rules skip: generated code, vendored code, and tests.

/// Vendored, bundled and generated code is not this repository's attack surface:
/// a finding there is the dependency's, reported with the wrong owner.
pub fn is_generated_path(path: &str) -> bool {
    [
        "node_modules/",
        "vendor/",
        "/vendor/",
        "/dist/",
        "/build/",
        "target/",
        "/target/",
        ".min.js",
        ".min.ts",
        ".bundle.js",
        ".generated.",
        "third_party/",
    ]
    .iter()
    .any(|needle| path.contains(needle))
}

/// Test and fixture code is not the shipped attack surface.
pub fn is_test_path(path: &str) -> bool {
    [
        "/tests/",
        "/test/",
        "_test.go",
        "tests.rs",
        ".test.js",
        ".test.ts",
        ".spec.js",
        ".spec.ts",
        "/fixtures/",
        "__tests__",
        "/examples/",
        "/benches/",
    ]
    .iter()
    .any(|needle| path.contains(needle))
}
