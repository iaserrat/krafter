//! PHP: a `foreach` over a superglobal, or `parse_str`, binds request input.

use super::bind;
use regex::Regex;

pub(super) fn bindings(lines: &[&str], start: usize, sink_line: usize) -> Vec<(String, String)> {
    // `foreach ($_GET as $k => $v)` binds both the key and the value.
    let each = Regex::new(
        r#"foreach\s*\(\s*\$(?:_GET|_POST|_REQUEST|_COOKIE|_FILES)\s+as\s+\$(\w+)(?:\s*=>\s*\$(\w+))?"#,
    )
    .expect("php foreach binding");
    let parsed = Regex::new(r#"parse_str\s*\([^,]+,\s*\$(\w+)"#).expect("php parse_str binding");
    let mut out: Vec<(String, String)> = Vec::new();
    for text in lines.iter().take(sink_line).skip(start) {
        if let Some(caps) = each.captures(text) {
            match (caps.get(1), caps.get(2)) {
                (Some(key), Some(value)) => {
                    bind(
                        &mut out,
                        key.as_str(),
                        "foreach key of a superglobal".to_string(),
                    );
                    bind(
                        &mut out,
                        value.as_str(),
                        "foreach value of a superglobal".to_string(),
                    );
                }
                (Some(value), None) => bind(
                    &mut out,
                    value.as_str(),
                    "foreach over a superglobal".to_string(),
                ),
                _ => {}
            }
        }
        if let Some(caps) = parsed.captures(text) {
            bind(&mut out, &caps[1], "written by parse_str".to_string());
        }
    }
    out
}
