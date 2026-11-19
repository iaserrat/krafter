//! JavaScript/TypeScript: destructuring a request object binds its keys.

use super::bind;
use regex::Regex;

pub(super) fn bindings(lines: &[&str], start: usize, sink_line: usize) -> Vec<(String, String)> {
    let destructure = Regex::new(r#"(?:const|let|var)\s*[\{\[]([^\}\]]*)[\}\]]\s*=\s*(.+)"#)
        .expect("js destructuring");
    let source = Regex::new(r#"req\.|request\.|ctx\.request|event\.(?:body|query)"#)
        .expect("js binding source");
    let mut out: Vec<(String, String)> = Vec::new();
    for text in lines.iter().take(sink_line).skip(start) {
        let Some(caps) = destructure.captures(text) else {
            continue;
        };
        let (Some(names), Some(rhs)) = (caps.get(1), caps.get(2)) else {
            continue;
        };
        if !source.is_match(rhs.as_str()) {
            continue;
        }
        for name in names.as_str().split(',') {
            let name = name.split(':').next().unwrap_or(name);
            bind(
                &mut out,
                name,
                format!("destructured from {}", rhs.as_str().trim()),
            );
        }
    }
    out
}
