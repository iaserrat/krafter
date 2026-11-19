//! The triage table over changed files.

mod routes;
mod sinks;

use super::classify;
use super::rules::Kind;
use super::scan::Scanner;
use std::collections::BTreeMap;

fn scan(path: &str, text: &str) -> Vec<super::scan::Hit> {
    Scanner::new().scan(path, text)
}
