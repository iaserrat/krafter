//! The plain-language sentence an evidence line uses for each class.

/// CWE to plain language, for the evidence line.
pub fn describe(class: &str) -> &'static str {
    match class {
        "sql_injection" => "user input reaches a query string instead of a bound parameter",
        "command_injection" => "user input reaches a shell command",
        "code_injection" => "user input is evaluated as code",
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
