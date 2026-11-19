//! Rust: an extractor type (`Query`, `Json`, `Path`, `Form`) binds input, by
//! name, by tuple position, or by destructured field.

use super::bind;
use regex::Regex;

/// Characters of the extractor line kept as evidence.
const EVIDENCE: usize = 60;

pub(super) fn bindings(lines: &[&str], start: usize, sink_line: usize) -> Vec<(String, String)> {
    let named = Regex::new(r#"\b(\w+)\s*:\s*(?:Option<)?(?:Query|Json|Path|Form)<(?:[^>]*)>"#)
        .expect("rust named extractor");
    let destructured = Regex::new(r#"(?:Query|Json|Path|Form)\(\s*\w+\s*\{([^}]*)\}"#)
        .expect("rust destructuring");
    // `Query(q)` binds the whole extractor; `q: Query<T>` binds it by name.
    let tuple =
        Regex::new(r#"(?:Query|Json|Path|Form)\(\s*(\w+)\s*\)"#).expect("rust tuple extractor");
    let extractor = Regex::new(r#"\b(?:Query|Json|Path|Form)<"#).expect("rust extractor");
    let mut out: Vec<(String, String)> = Vec::new();
    for text in lines.iter().take(sink_line).skip(start) {
        if !extractor.is_match(text) {
            continue;
        }
        for caps in named.captures_iter(text) {
            bind(
                &mut out,
                &caps[1],
                format!(
                    "extracted by {}",
                    text.trim().chars().take(EVIDENCE).collect::<String>()
                ),
            );
        }
        for caps in tuple.captures_iter(text) {
            bind(&mut out, &caps[1], "bound by an extractor".to_string());
        }
        for caps in destructured.captures_iter(text) {
            for field in caps[1].split(',') {
                let field = field.split(':').next().unwrap_or(field);
                if field.trim() == ".." {
                    continue;
                }
                bind(&mut out, field, "destructured extractor field".to_string());
            }
        }
    }
    out
}
