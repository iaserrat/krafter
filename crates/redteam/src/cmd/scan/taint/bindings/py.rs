//! Python: the parameters of a decorated route handler are request input.

use super::bind;
use regex::Regex;

/// Parameter names that precede the request in a framework signature.
const FRAMEWORK: &[&str] = &["self", "cls", "request", "db", "session"];
/// The decorator lines above a handler that mark it as a route.
const DECORATOR_LOOKBACK: usize = 3;

pub(super) fn bindings(lines: &[&str], start: usize, sink_line: usize) -> Vec<(String, String)> {
    let def = Regex::new(r#"^\s*(?:async\s+)?def\s+\w+\s*\(([^)]*)\)"#).expect("py def");
    let route = Regex::new(r#"^\s*@(?:app|router|bp|api)\.\w+\("#).expect("py route");
    let decorated = lines
        .iter()
        .take(sink_line)
        .skip(start.saturating_sub(DECORATOR_LOOKBACK))
        .any(|text| route.is_match(text));
    let mut out: Vec<(String, String)> = Vec::new();
    if !decorated {
        return out;
    }
    for text in lines.iter().take(sink_line).skip(start) {
        let Some(caps) = def.captures(text) else {
            continue;
        };
        for param in caps[1].split(',') {
            let name = param.split([':', '=']).next().unwrap_or("").trim();
            if name.is_empty() || FRAMEWORK.contains(&name) {
                continue;
            }
            if !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
                continue;
            }
            bind(&mut out, name, "route handler parameter".to_string());
        }
    }
    out
}
