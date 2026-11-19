//! GraphQL SDL and protobuf: block declarations, each field keyed by its owner.

use std::collections::BTreeMap;

/// Prefixes a GraphQL declaration opens a block with (`type User`, `enum Role`).
const GRAPHQL_OPENERS: &[&str] = &["type ", "input ", "interface ", "enum "];
/// Words that end a declared name (`type User {`, `field: String`).
const NAME_STOPS: [char; 5] = ['{', ' ', '(', ':', '!'];
/// Block declarations of a `.proto` file.
const PROTO_OPENERS: &[&str] = &["message ", "enum "];
/// Index of the field name among a protobuf field's tokens: `int32 id = 1;`.
const PROTO_FIELD: usize = 1;

/// GraphQL SDL: types, their fields, arguments and enum values.
pub(super) fn graphql(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut current: Option<String> = None;
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        if let Some(opener) = GRAPHQL_OPENERS.iter().find(|o| line.starts_with(**o)) {
            let name = declared(line, opener);
            out.insert(format!("type {name}@{}", index + 1), line.to_string());
            current = Some(name);
            continue;
        }
        if line == "}" {
            current = None;
            continue;
        }
        let Some(owner) = current.as_ref() else {
            continue;
        };
        let field = line.split(NAME_STOPS).next().unwrap_or_default();
        if !field.is_empty() {
            out.insert(format!("field {owner}.{field}"), line.to_string());
        }
    }
    out
}

/// Protobuf: messages, their fields with tag numbers, and enums.
pub(super) fn proto(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut current: Option<String> = None;
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if let Some(opener) = PROTO_OPENERS.iter().find(|o| line.starts_with(**o)) {
            let name = declared(line, opener);
            out.insert(
                format!("{}{name}@{}", opener.trim(), index + 1),
                line.to_string(),
            );
            current = Some(name);
            continue;
        }
        if line == "}" {
            current = None;
            continue;
        }
        let Some(owner) = current.as_ref() else {
            continue;
        };
        if !line.ends_with(';') {
            continue;
        }
        let field = line
            .split(['=', ' ', ';'])
            .filter(|t| !t.is_empty())
            .nth(PROTO_FIELD)
            .unwrap_or_default();
        if !field.is_empty() {
            out.insert(format!("field {owner}.{field}"), line.to_string());
        }
    }
    out
}

/// The name a declaration opens with, after its `opener` keyword.
fn declared(line: &str, opener: &str) -> String {
    line.strip_prefix(opener)
        .unwrap_or(line)
        .split(['{', ' ', '('])
        .next()
        .unwrap_or_default()
        .to_string()
}
