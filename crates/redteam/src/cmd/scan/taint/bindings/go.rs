//! Go: a framework binder (`ShouldBind`, `Decode`) fills the named variable.

use super::bind;
use regex::Regex;

pub(super) fn bindings(lines: &[&str], start: usize, sink_line: usize) -> Vec<(String, String)> {
    let binder =
        Regex::new(r#"(?:Should)?Bind\w*\(&(\w+)\)|(?:Decode)\(&(\w+)\)"#).expect("go binder");
    let mut out: Vec<(String, String)> = Vec::new();
    for text in lines.iter().take(sink_line).skip(start) {
        let Some(caps) = binder.captures(text) else {
            continue;
        };
        let name = caps.get(1).or_else(|| caps.get(2)).map(|m| m.as_str());
        if let Some(name) = name {
            bind(&mut out, name, "bound by the framework".to_string());
        }
    }
    out
}
