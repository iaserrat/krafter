//! Wire contracts: OpenAPI (JSON), GraphQL SDL and protobuf, diffed the same way
//! as source symbols. A removed operation or field breaks a client exactly like a
//! removed function breaks a caller. OpenAPI in YAML is reported unmeasured: this
//! build has no YAML parser, and a hand-rolled one would guess.

mod idl;
mod openapi;
mod wire;

#[cfg(test)]
mod tests;

use crate::cmd::assess::model::{Candidate, Reason};
pub use wire::{Wire, classify};

/// Candidates for one wire file: operations, fields and enum values that left,
/// appeared, or changed type.
pub fn compare(path: &str, was_text: &str, now_text: &str) -> Vec<Candidate> {
    let (was, now) = if path.ends_with(".json") {
        (openapi::read(was_text), openapi::read(now_text))
    } else if path.ends_with(".proto") {
        (idl::proto(was_text), idl::proto(now_text))
    } else {
        (idl::graphql(was_text), idl::graphql(now_text))
    };
    let mut out = Vec::new();
    for (key, before) in &was {
        match now.get(key) {
            None => out.push(candidate(path, Reason::Removed, key, Some(before), None)),
            Some(after) if after != before => {
                out.push(candidate(
                    path,
                    Reason::SignatureChanged,
                    key,
                    Some(before),
                    Some(after),
                ));
            }
            Some(_) => {}
        }
    }
    for (key, after) in &now {
        if !was.contains_key(key) {
            out.push(candidate(path, Reason::Added, key, None, Some(after)));
        }
    }
    out
}

/// `kind symbol@line`: the symbol and the line a reader can find it on.
struct Key {
    kind: String,
    symbol: String,
    line: usize,
}

fn split_key(key: &str) -> Key {
    let (kind, rest) = key.split_once(' ').unwrap_or(("schema", key));
    let (symbol, line) = match rest.rsplit_once('@') {
        Some((symbol, line)) => (symbol, line.parse().unwrap_or(0)),
        None => (rest, 0),
    };
    Key {
        kind: kind.to_string(),
        symbol: symbol.to_string(),
        line,
    }
}

fn candidate(
    path: &str,
    reason: Reason,
    key: &str,
    before: Option<&String>,
    after: Option<&String>,
) -> Candidate {
    let key = split_key(key);
    Candidate {
        public: true,
        exported_via: None,
        id: String::new(),
        accepted: false,
        path: path.to_string(),
        symbol: key.symbol,
        kind: key.kind,
        line: key.line,
        reason,
        semver: reason.semver(),
        breaking: reason.breaking(),
        detail: None,
        from: None,
        to: None,
        suppressed: false,
        before: before.cloned(),
        after: after.cloned(),
    }
}
