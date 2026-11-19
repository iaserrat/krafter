pub fn is_sensitive_path(path: &str) -> bool {
    let path = path.to_ascii_lowercase();
    HOT.iter().any(|needle| path.contains(needle))
}

// An artifact or a privileged route that must not be publicly readable. A
// protocol endpoint (graphql, swagger, openapi, metrics) is a live route, not an
// exposure: a public GraphQL endpoint is a documented surface, not a leak.
const HOT: &[&str] = &[
    "admin", "debug", ".env", ".git", "backup", "actuator", "console", "internal", "private",
    "phpinfo",
];
