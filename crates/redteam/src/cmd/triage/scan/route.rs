//! The HTTP verb and route a hit carries, when the framework makes them literal.

pub(super) fn infer_method(matched: &str) -> Option<String> {
    let upper = matched.to_ascii_uppercase();
    ["POST", "PUT", "PATCH", "DELETE", "GET"]
        .iter()
        .find(|m| upper.contains(&format!("{m}(")))
        .map(|m| m.to_string())
}

/// A Next.js route handler has no path in the source: the file path is the route.
pub(super) fn next_route(path: &str) -> Option<String> {
    let rest = path.strip_prefix("app/")?.strip_suffix("/route.ts")?;
    Some(rest.replace('[', ":").replace(']', ""))
}

pub(super) fn normalize_route(raw: &str) -> String {
    let route = raw.trim();
    let route = route
        .strip_suffix('/')
        .filter(|r| !r.is_empty())
        .unwrap_or(route);
    if route.starts_with('/') {
        route.to_string()
    } else {
        format!("/{route}")
    }
}

pub(super) fn line_of(text: &str, idx: usize) -> u32 {
    text.as_bytes()[..idx]
        .iter()
        .filter(|b| **b == b'\n')
        .count() as u32
        + 1
}
