//! Reachability, cheaply: does the sink's statement touch a variable that came
//! from request input in the same function? A function-local data-flow check,
//! not a whole-program one. It refuses to guess across files or calls, and it
//! reports the forwarding chain it used so the reader can check it.

mod bindings;
mod evidence;
mod grow;
mod guard;
mod propagate;

#[cfg(test)]
mod tests;

pub use bindings::bindings;
pub use propagate::flow;

use regex::Regex;
use std::sync::OnceLock;

const LOOKBACK_LINES: usize = 80;
const MAX_STATEMENT_LINES: usize = 8;
const PROPAGATION_PASSES: usize = 3;

const ASSIGNMENT: &str =
    r"(?:let\s+(?:mut\s+)?|const\s+|var\s+|mut\s+)?(\w+)\s*(?::\s*[^=;]+)?(?:=|:=)\s*(.+)$";

/// Encoding and validation calls that end the flow. Deliberately short: a call
/// that merely looks safe (escape, sanitize) is not on the list for SQL.
const SANITIZERS: &str = r"basename\(|secure_filename\(|filepath\.Base\(|canonicalize\(|parseInt\(|parse::<|\bint\(|Number\(|uuid::Uuid::new_v4|as_str\(\)\.parse";

/// A validation between the input and the sink that names the same variable —
/// a host allowlist, a scheme check, a URL parse compared against a constant.
const GUARDS: &str = r#"new URL\(|allowlist|is_safe_url|url_has_allowed_hostname|isAllowed|allowedHosts|allowed_hosts|\.host\s*===?|startsWith\(\s*['\"](?:https?:)?//|validate_url|is_allowed|assert_(?:host|url)|\.test\(|\.match\("#;

#[derive(Debug, PartialEq)]
pub struct Flow {
    pub via: Vec<String>,
    pub direct: bool,
}

pub fn sources(patterns: &[&'static str]) -> &'static [Regex] {
    static CACHE: OnceLock<std::sync::Mutex<std::collections::HashMap<usize, &'static [Regex]>>> =
        OnceLock::new();
    let key = patterns.as_ptr() as usize;
    let cache = CACHE.get_or_init(Default::default);
    let mut guard = cache.lock().expect("taint cache");
    if let Some(hit) = guard.get(&key) {
        return hit;
    }
    let compiled: &'static [Regex] = Box::leak(
        patterns
            .iter()
            .map(|p| Regex::new(p).expect("source pattern"))
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    );
    guard.insert(key, compiled);
    compiled
}

fn sanitizer() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(SANITIZERS).expect("sanitizer pattern"))
}

/// The statement starting at `line`, extended while parentheses are open, so a
/// multi-line call is judged as one expression.
pub fn statement(lines: &[&str], line: usize) -> String {
    let mut out = String::new();
    let mut depth = 0i32;
    for text in lines.iter().skip(line).take(MAX_STATEMENT_LINES) {
        out.push_str(text);
        out.push('\n');
        depth += balance(text);
        if depth <= 0 {
            break;
        }
    }
    out
}

fn balance(text: &str) -> i32 {
    let mut depth = 0;
    let mut quote = None;
    for ch in text.chars() {
        match (quote, ch) {
            (None, '\'') | (None, '"') | (None, '`') => quote = Some(ch),
            (Some(q), c) if c == q => quote = None,
            (None, '(') | (None, '[') | (None, '{') => depth += 1,
            (None, ')') | (None, ']') | (None, '}') => depth -= 1,
            _ => {}
        }
    }
    depth
}

pub(super) use guard::contains_word;
