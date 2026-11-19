//! The walk itself: one function body at a time, following calls by name and
//! recording the hops, sinks and controls it finds.

use super::classify::{called_names, control, request_names};
use super::parse::{block, read};
use super::{BODY_LINES, MAX_DEPTH, MAX_HOPS};

use super::record::{Control, Hop, Tracer};

impl Tracer<'_> {
    /// Walk from the entry. `param` overrides which input names count.
    pub(super) fn walk(&mut self, path: &str, line: usize, param: Option<&str>) {
        self.step(path, line, param, 0, true);
    }

    fn step(&mut self, path: &str, line: usize, param: Option<&str>, depth: usize, first: bool) {
        if depth > MAX_DEPTH || self.hops.len() >= MAX_HOPS {
            self.unresolved
                .insert(format!("{path}:{line}: depth or hop budget exhausted"));
            return;
        }
        if !self.visited.insert(format!("{path}:{line}")) {
            return;
        }
        let Some(text) = read(self.repo, path) else {
            self.unresolved.insert(format!("{path}: unreadable"));
            return;
        };
        let Some(lang) = crate::cmd::scan::rules::lang_for(path) else {
            self.unresolved
                .insert(format!("{path}: no rule table for this language"));
            return;
        };
        let lines: Vec<&str> = text.lines().collect();
        let Some(span) = block(&lines, line) else {
            self.unresolved
                .insert(format!("{path}:{line}: no enclosing function"));
            return;
        };
        self.hops.push(Hop {
            path: path.to_string(),
            line,
            what: if first {
                "entry".to_string()
            } else {
                format!("call into {path}:{line}")
            },
        });
        let body = &lines[span.start..span.end.min(span.start + BODY_LINES)];
        let sources: Vec<String> = match param {
            Some(p) => vec![p.to_string()],
            None => request_names(body),
        };
        for (offset, statement) in body.iter().enumerate() {
            let number = span.start + offset + 1;
            if let Some(kind) = control(statement) {
                self.controls.push(Control {
                    path: path.to_string(),
                    line: number,
                    kind,
                });
            }
            self.sink(path, number, lang, statement, &sources);
            for callee in called_names(statement) {
                let Some(definitions) = self.index.definitions.get(&callee) else {
                    continue;
                };
                for (def_path, def_line) in definitions {
                    self.step(def_path, *def_line, param, depth + 1, false);
                }
            }
        }
    }
}
