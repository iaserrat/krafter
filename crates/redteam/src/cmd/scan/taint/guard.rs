//! What clears a flow: a validation line naming the same variable, and the
//! function boundary that stops one handler's variables reaching another's.

use super::GUARDS;
use regex::Regex;
use std::sync::OnceLock;

fn guard() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(GUARDS).expect("guard pattern"))
}

/// A validation line between the input and the sink that names the variable.
pub(super) fn guarded(lines: &[&str], start: usize, sink_line: usize, var: &str) -> bool {
    guarded_text(lines, start, sink_line, var)
}

pub(super) fn guarded_text(lines: &[&str], start: usize, sink_line: usize, needle: &str) -> bool {
    lines
        .iter()
        .take(sink_line)
        .skip(start)
        .any(|text| guard().is_match(text) && text.contains(needle))
}

/// Index of the first line of the function or handler holding `line`, so a
/// variable from a neighbouring handler cannot taint this sink.
pub(super) fn function_start(lines: &[&str], line: usize, boundary: &str) -> usize {
    static CACHE: OnceLock<std::sync::Mutex<std::collections::HashMap<usize, &'static Regex>>> =
        OnceLock::new();
    let key = boundary.as_ptr() as usize;
    let cache = CACHE.get_or_init(Default::default);
    let mut guard_cache = cache.lock().expect("boundary cache");
    let re = match guard_cache.get(&key) {
        Some(re) => *re,
        None => {
            let compiled: &'static Regex =
                Box::leak(Regex::new(boundary).expect("boundary pattern").into());
            guard_cache.insert(key, compiled);
            compiled
        }
    };
    let mut start = 0;
    for (idx, text) in lines.iter().enumerate().take(line) {
        if re.is_match(text) {
            start = idx;
        }
    }
    start
}

pub(crate) fn contains_word(haystack: &str, needle: &str) -> bool {
    let bytes = haystack.as_bytes();
    let mut from = 0;
    while let Some(pos) = haystack[from..].find(needle) {
        let start = from + pos;
        let end = start + needle.len();
        let before = start == 0 || !is_word(bytes[start - 1]);
        let after = end >= bytes.len() || !is_word(bytes[end]);
        if before && after {
            return true;
        }
        from = end;
    }
    false
}

fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}
