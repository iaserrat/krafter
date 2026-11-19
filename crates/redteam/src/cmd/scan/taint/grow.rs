//! Growing the tainted set: one pass for assignments that read request input,
//! then passes that follow a tainted variable into the next one.

use super::sanitizer;
use regex::Regex;

/// Characters of an assignment's right-hand side kept as evidence.
const SOURCE_EVIDENCE: usize = 80;
/// Characters of a propagated right-hand side kept as evidence.
const PROPAGATED_EVIDENCE: usize = 60;

/// One function's taint window, and the state the passes grow.
pub(super) struct Window<'a> {
    pub lines: &'a [&'a str],
    pub start: usize,
    pub sink_line: usize,
}

/// The first pass: an assignment whose right-hand side is request input.
pub(super) fn source_pass(
    window: &Window<'_>,
    assignment: &Regex,
    sources: &[Regex],
    safe: Option<&Regex>,
    tainted: &mut Vec<String>,
    chain: &mut Vec<(String, String)>,
) {
    let (lines, start, line) = (window.lines, window.start, window.sink_line);
    for text in lines.iter().take(line).skip(start) {
        let Some((name, rhs)) = assigned(assignment, text) else {
            continue;
        };
        if sanitizer().is_match(&rhs) || safe.is_some_and(|safe| safe.is_match(&rhs)) {
            continue;
        }
        if sources.iter().any(|re| re.is_match(&rhs)) {
            tainted.push(name.clone());
            chain.push((name, rhs.trim().chars().take(SOURCE_EVIDENCE).collect()));
        }
    }
}

/// Later passes: an assignment that reads a variable already known tainted.
pub(super) fn propagate_pass(
    window: &Window<'_>,
    assignment: &Regex,
    tainted: &mut Vec<String>,
    chain: &mut Vec<(String, String)>,
) {
    let (lines, start, line) = (window.lines, window.start, window.sink_line);
    for text in lines.iter().take(line).skip(start) {
        let Some((name, rhs)) = assigned(assignment, text) else {
            continue;
        };
        if tainted.contains(&name) {
            continue;
        }
        if let Some(source_var) = tainted
            .iter()
            .find(|v| super::contains_word(&rhs, v))
            .cloned()
        {
            tainted.push(name.clone());
            chain.push((
                name,
                format!(
                    "{} (from {source_var})",
                    rhs.trim()
                        .chars()
                        .take(PROPAGATED_EVIDENCE)
                        .collect::<String>()
                ),
            ));
        }
    }
}

/// `name = rhs` from one assignment line.
fn assigned(assignment: &Regex, text: &str) -> Option<(String, String)> {
    let caps = assignment.captures(text)?;
    match (caps.get(1), caps.get(2)) {
        (Some(name), Some(rhs)) => Some((name.as_str().to_string(), rhs.as_str().to_string())),
        _ => None,
    }
}
