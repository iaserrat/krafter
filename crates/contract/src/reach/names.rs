//! The names a re-export line makes public: `pub use a::Thing` in Rust,
//! `export { Thing }` in TypeScript.

/// `a::Thing as Alias, b::Other` (after `pub use `) to `["Thing", "Other"]`.
pub(super) fn reexport(body: &str) -> Vec<String> {
    let body = body.trim_end_matches(';').trim();
    let listed = body
        .split_once('{')
        .map(|(_, rest)| rest.trim_end_matches('}'))
        .unwrap_or(body);
    listed
        .split(',')
        .filter_map(|part| part.trim().split(" as ").next())
        .filter_map(|part| part.trim().rsplit("::").next())
        .map(|name| name.trim().to_string())
        .filter(|name| !name.is_empty())
        .collect()
}

/// `a as b, c, default as d` (after `export `) to the local names.
pub(super) fn export(body: &str) -> Vec<String> {
    let body = body.trim_end_matches(';').trim();
    let listed = body
        .split_once('{')
        .map(|(_, rest)| rest.trim_end_matches('}'))
        .unwrap_or(body);
    listed
        .split(',')
        .filter_map(|part| part.split(" as ").next())
        .map(|n| n.trim().to_string())
        .filter(|n| !n.is_empty() && !n.starts_with("default"))
        .collect()
}
