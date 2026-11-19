//! Names bound from request input without an `=` of the plain form: JS
//! destructuring, FastAPI parameters, Go binder arguments, Rust extractors.
//! Returns (name, evidence) pairs.

mod go;
mod js;
mod php;
mod py;
mod rs;

use super::super::rules::Family;

/// The bound names in the taint window, each with the line that binds it.
pub fn bindings(
    family: Family,
    lines: &[&str],
    start: usize,
    sink_line: usize,
) -> Vec<(String, String)> {
    match family {
        Family::Js => js::bindings(lines, start, sink_line),
        Family::Py => py::bindings(lines, start, sink_line),
        Family::Go => go::bindings(lines, start, sink_line),
        Family::Php => php::bindings(lines, start, sink_line),
        Family::Rs => rs::bindings(lines, start, sink_line),
    }
}

/// Add one binding, ignoring blanks, `_` and repeats.
pub(super) fn bind(out: &mut Vec<(String, String)>, name: &str, evidence: String) {
    let name = name.trim();
    if name.is_empty() || name == "_" || out.iter().any(|(n, _)| n == name) {
        return;
    }
    out.push((name.to_string(), evidence));
}
