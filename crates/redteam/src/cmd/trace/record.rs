//! What a trace records: hops, sinks, controls, and the state the walk carries.

use std::collections::BTreeSet;
use std::path::Path;

use super::classify::sink_class;
use super::index::Index;

/// Characters of a sink statement kept as evidence.
const STATEMENT_CHARS: usize = 120;

pub(super) struct Hop {
    pub(super) path: String,
    pub(super) line: usize,
    pub(super) what: String,
}

pub(super) struct Sink {
    pub(super) path: String,
    pub(super) line: usize,
    pub(super) class: &'static str,
    pub(super) statement: String,
}

pub(super) struct Control {
    pub(super) path: String,
    pub(super) line: usize,
    pub(super) kind: &'static str,
}

pub(super) struct Tracer<'a> {
    pub(super) repo: &'a Path,
    pub(super) index: &'a Index,
    pub(super) hops: Vec<Hop>,
    pub(super) sinks: Vec<Sink>,
    pub(super) controls: Vec<Control>,
    pub(super) unresolved: BTreeSet<String>,
    pub(super) visited: BTreeSet<String>,
}

impl<'a> Tracer<'a> {
    pub(super) fn new(repo: &'a Path, index: &'a Index) -> Self {
        Self {
            repo,
            index,
            hops: Vec::new(),
            sinks: Vec::new(),
            controls: Vec::new(),
            unresolved: BTreeSet::new(),
            visited: BTreeSet::new(),
        }
    }
    /// Record a sink, and say so when no input is visible on its line.
    pub(super) fn sink(
        &mut self,
        path: &str,
        number: usize,
        lang: &'static crate::cmd::scan::rules::Lang,
        statement: &str,
        sources: &[String],
    ) {
        let Some(class) = sink_class(lang, statement) else {
            return;
        };
        let takes_input = sources.iter().any(|s| statement.contains(s.as_str()));
        self.sinks.push(Sink {
            path: path.to_string(),
            line: number,
            class,
            statement: statement.trim().chars().take(STATEMENT_CHARS).collect(),
        });
        if !takes_input {
            self.unresolved.insert(format!(
                "{path}:{number}: sink without a visible input on this line; confirm the data flow by reading it"
            ));
        }
    }
}
