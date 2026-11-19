//! Reading the repository: an `path:line` entry, a file's text, and the line
//! range of the function that encloses a line.

use std::path::Path;

/// A handler to start from.
pub(super) struct Entry {
    pub path: String,
    pub line: usize,
}

impl Entry {
    pub(super) fn parse(entry: &str) -> anyhow::Result<Self> {
        let (path, line) = entry
            .rsplit_once(':')
            .ok_or_else(|| anyhow::anyhow!("--entry path:line"))?;
        Ok(Self {
            path: path.to_string(),
            line: line
                .parse()
                .map_err(|_| anyhow::anyhow!("--entry path:line"))?,
        })
    }
}

/// A function body's line range: `start` is the definition line, `end` the last
/// line inside it.
pub(super) struct Block {
    pub start: usize,
    pub end: usize,
}

pub(super) fn read(repo: &Path, path: &str) -> Option<String> {
    repo::source::read_source(&repo.join(path)).map(|b| String::from_utf8_lossy(&b).to_string())
}

/// Keywords that open a function in the languages the tracer reads.
const OPENERS: &[&str] = &[
    "fn ",
    "def ",
    "func ",
    "function ",
    "pub fn ",
    "pub async fn ",
    "async fn ",
];

/// The enclosing function's line range, from the definition above `line` to the
/// first line that closes it at the same indentation.
pub(super) fn block(lines: &[&str], line: usize) -> Option<Block> {
    let at = line.checked_sub(1)?;
    let open = (0..=at.min(lines.len().saturating_sub(1)))
        .rev()
        .find(|i| {
            let text = lines[*i].trim_start();
            OPENERS.iter().any(|k| text.starts_with(k))
        })?;
    let indent = lines[open].len() - lines[open].trim_start().len();
    let mut depth = 0i32;
    for (offset, current) in lines[open..].iter().enumerate() {
        for c in current.chars() {
            if c == '{' {
                depth += 1;
            } else if c == '}' {
                depth -= 1;
            }
        }
        let this_indent = current.len() - current.trim_start().len();
        if offset > 0 && depth <= 0 && this_indent <= indent && !current.trim().is_empty() {
            return Some(Block {
                start: open,
                end: open + offset,
            });
        }
    }
    Some(Block {
        start: open,
        end: lines.len(),
    })
}
