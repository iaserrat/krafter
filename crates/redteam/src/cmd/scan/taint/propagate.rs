//! The flow itself: from the sink statement back to the assignment that took
//! request input, plus the propagation passes that follow one variable into the
//! next within the same function.

use super::evidence::evidence;
use super::grow::{Window, propagate_pass, source_pass};
use super::guard::{function_start, guarded, guarded_text};
use super::{ASSIGNMENT, Flow, LOOKBACK_LINES, PROPAGATION_PASSES, bindings, sanitizer, statement};
use crate::cmd::scan::rules::Family;
use regex::Regex;

/// The flow into a sink statement, or None when nothing reachable feeds it.
pub fn flow(
    lines: &[&str],
    line: usize,
    sources: &[Regex],
    boundary: &str,
    safe: Option<&Regex>,
    family: Family,
) -> Option<Flow> {
    let statement = statement(lines, line);
    if sanitizer().is_match(&statement) {
        return None;
    }
    let start = function_start(lines, line, boundary).max(line.saturating_sub(LOOKBACK_LINES));
    let inline: Vec<String> = sources
        .iter()
        .filter_map(|re| re.find(&statement).map(|m| m.as_str().to_string()))
        .collect();
    if !inline.is_empty() {
        if inline
            .iter()
            .any(|text| guarded_text(lines, start, line, text))
        {
            return None;
        }
        return Some(Flow {
            via: Vec::new(),
            direct: true,
        });
    }
    let mut chain = bindings(family, lines, start, line);
    let mut tainted: Vec<String> = chain.iter().map(|(name, _)| name.clone()).collect();
    let assignment = Regex::new(ASSIGNMENT).expect("assignment pattern");
    let window = Window {
        lines,
        start,
        sink_line: line,
    };
    source_pass(
        &window,
        &assignment,
        sources,
        safe,
        &mut tainted,
        &mut chain,
    );
    for _ in 0..PROPAGATION_PASSES {
        propagate_pass(&window, &assignment, &mut tainted, &mut chain);
    }
    let reached: Vec<String> = tainted
        .iter()
        .filter(|v| super::contains_word(&statement, v))
        .filter(|v| !guarded(lines, start, line, v))
        .cloned()
        .collect();
    if reached.is_empty() {
        return None;
    }
    Some(Flow {
        via: evidence(&reached, &chain),
        direct: false,
    })
}
