//! One hit: kind, line, symbol, method, route, and the matched text.

use super::super::rules::{Kind, Rule};
use super::route::{infer_method, next_route, normalize_route};
use regex::Regex;

/// Characters of the matched text kept as the detail.
const DETAIL_CHARS: usize = 80;

#[derive(Clone, Debug)]
pub struct Hit {
    pub kind: Kind,
    /// Enclosing definition at the hit, for a stable id.
    pub symbol: String,
    pub framework: &'static str,
    pub line: u32,
    pub method: Option<String>,
    pub route: Option<String>,
    pub detail: String,
}

pub(super) fn make(
    rule: &Rule,
    path: &str,
    line: u32,
    matched: &str,
    re: &Regex,
    text: &str,
) -> Hit {
    let capture = |group: Option<usize>| {
        group
            .and_then(|g| re.captures(matched).and_then(|c| c.get(g)))
            .map(|c| c.as_str().to_string())
    };
    let method = capture(rule.method_group)
        .map(|m| m.to_ascii_uppercase())
        .filter(|m| m != "ALL" && m != "ANY")
        .or_else(|| infer_method(matched));
    let route = match rule.kind {
        Kind::Route => capture(rule.route_group)
            .or_else(|| next_route(path))
            .map(|r| normalize_route(&r)),
        _ => None,
    };
    Hit {
        kind: rule.kind,
        symbol: repo::id::enclosing(text, line).unwrap_or_default(),
        framework: rule.framework,
        line,
        method,
        route,
        detail: matched.trim().chars().take(DETAIL_CHARS).collect(),
    }
}
