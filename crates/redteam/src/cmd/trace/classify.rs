//! What a statement is: a request-shaped name, a guard or control, a sink
//! class from the rule table, and the callees it names.

use regex::Regex;
use std::collections::BTreeSet;

/// Calls that guard or validate input, and the kind of control each is.
const GUARDS: &[&str] = &[
    "authorize",
    "authorize!",
    "require_auth",
    "require_role",
    "is_admin",
    "check_owner",
    "checkownership",
    "ownership",
    "can_access",
    "validate",
    "sanitize",
    "escape",
    "encode",
    "parse_int",
    "schema.parse",
    "validator",
];

/// Names that look like request input in a handler body.
const REQUEST_NAMES: &[&str] = &[
    "req", "request", "params", "query", "body", "form", "args", "data",
];

/// Words that look like calls but are not defined in the repository.
const NOT_CALLEES: &[&str] = &[
    "if", "for", "while", "match", "switch", "return", "print", "println", "format", "len", "Ok",
    "Err", "Some", "None",
];

pub(super) fn request_names(body: &[&str]) -> Vec<String> {
    let mut names: BTreeSet<String> = BTreeSet::new();
    for line in body {
        for token in line.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.')) {
            if REQUEST_NAMES.contains(&token) {
                names.insert(token.to_string());
            }
        }
    }
    names.into_iter().collect()
}

pub(super) fn control(line: &str) -> Option<&'static str> {
    let lower = line.to_lowercase();
    let guard = GUARDS.iter().find(|g| lower.contains(*g))?;
    Some(match *guard {
        "authorize" | "authorize!" | "require_auth" | "require_role" | "is_admin" => "auth",
        "check_owner" | "checkownership" | "ownership" | "can_access" => "ownership",
        "validate" | "schema.parse" | "validator" | "parse_int" => "validation",
        _ => "encoding",
    })
}

pub(super) fn sink_class(
    lang: &'static crate::cmd::scan::rules::Lang,
    statement: &str,
) -> Option<&'static str> {
    for rule in lang.rules() {
        let Ok(pattern) = Regex::new(rule.sink) else {
            continue;
        };
        if pattern.is_match(statement) {
            return Some(rule.class);
        }
    }
    None
}

pub(super) fn called_names(statement: &str) -> Vec<String> {
    let Ok(call) = Regex::new(r"([A-Za-z_][A-Za-z0-9_]*)\s*\(") else {
        return Vec::new();
    };
    call.captures_iter(statement)
        .map(|c| c[1].to_string())
        .filter(|n| !NOT_CALLEES.contains(&n.as_str()))
        .collect()
}
