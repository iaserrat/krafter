//! Stable finding ids: `group\0reason\0path\0symbol\0occurrence`, hashed to ten
//! hex digits. No line number, so an id survives edits that move code; the
//! occurrence index keeps two findings of one class in one symbol distinct.

use sha2::{Digest, Sha256};

const HEX: usize = 10;
const IDENT_START: fn(u8) -> bool = |b: u8| b.is_ascii_alphabetic() || b == b'_' || b == b'$';
const KEYWORDS: &[&str] = &[
    "fn ",
    "def ",
    "func ",
    "function ",
    "class ",
    "struct ",
    "enum ",
    "interface ",
    "impl ",
    "trait ",
    "module ",
    "namespace ",
];
/// Visibility and modifier prefixes that precede the keyword on a declaration.
const MODIFIERS: &[&str] = &[
    "pub(crate) ",
    "pub(super) ",
    "pub ",
    "async ",
    "export ",
    "default ",
    "static ",
    "unsafe ",
    "extern ",
    "public ",
    "private ",
    "protected ",
    "final ",
    "override ",
];

/// `q-1a2b3c4d5e` for group `q`, same input same id.
pub fn make(group: char, reason: &str, path: &str, symbol: &str, occurrence: u32) -> String {
    let mut hasher = Sha256::new();
    hasher.update(group.to_string().as_bytes());
    hasher.update([0]);
    hasher.update(reason.as_bytes());
    hasher.update([0]);
    hasher.update(path.as_bytes());
    hasher.update([0]);
    hasher.update(symbol.as_bytes());
    hasher.update([0]);
    hasher.update(occurrence.to_string().as_bytes());
    let digest = hasher.finalize();
    let hex: String = digest
        .iter()
        .take(HEX / 2)
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("{group}-{hex}")
}

/// The nearest named definition at or above `line` (1-based), for the symbol
/// term of an id. None when the file has no recognisable definition above it.
pub fn enclosing(text: &str, line: u32) -> Option<String> {
    let mut found = None;
    for (n, current) in text.lines().enumerate() {
        if n + 1 > line as usize {
            break;
        }
        if let Some(name) = definition(current) {
            found = Some(name);
        }
    }
    found
}

fn definition(line: &str) -> Option<String> {
    let mut rest = line.trim_start();
    while let Some(stripped) = MODIFIERS.iter().find_map(|m| rest.strip_prefix(*m)) {
        rest = stripped;
    }
    let keyword = KEYWORDS.iter().find(|k| rest.starts_with(**k))?;
    let name: String = rest[keyword.len()..]
        .chars()
        .take_while(|c| IDENT_START(c.to_ascii_lowercase() as u8) || c.is_ascii_digit())
        .collect();
    if name.is_empty() { None } else { Some(name) }
}

#[cfg(test)]
mod tests;
