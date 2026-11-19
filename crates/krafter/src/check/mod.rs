//! `krafter check` — the pre-merge verdict in one call: quality, contract and
//! attack surface, each with its own gate, plus the exit code a CI or hook uses.
//! Findings recorded in `.krafter/accepted` never reach a gate.

mod document;
mod gate;
mod live;
mod report;
mod threshold;

pub use document::document;
pub use live::ids;
pub use report::brief;

use crate::json;
use anyhow::Result;

use threshold::threshold;

pub const PASS: &str = "pass";
pub const WARN: &str = "warn";
pub const FAIL: &str = "fail";
/// Coupling confidence below which a missed co-change is not worth a warning.
pub const COUPLING_CONFIDENCE: f64 = 0.6;
/// Clone size above which duplication is a warning rather than a note.
pub const CLONE_LINES: u64 = 20;
/// Lines `--format brief` may print, header included.
pub const BRIEF_LINES: usize = 10;
/// Quality candidates in the document when `--top` says nothing.
const DEFAULT_TOP: usize = 10;

#[derive(clap::Args)]
pub struct Args {
    /// Exit 2 when any section reaches this gate (warn|fail).
    #[arg(long)]
    pub(crate) fail_on: Option<String>,

    /// Output: json (default), md, or brief (at most ten lines, for hooks).
    #[arg(long)]
    pub(crate) format: Option<String>,

    /// Max quality candidates in the report.
    #[arg(long, default_value_t = DEFAULT_TOP)]
    pub(crate) top: usize,
}

impl Default for Args {
    fn default() -> Self {
        Self {
            fail_on: None,
            format: None,
            top: DEFAULT_TOP,
        }
    }
}

pub fn run(a: Args, ctx: &repo::Ctx) -> Result<()> {
    let doc = document(&a, ctx)?;
    let tripped = gate::gate_rank(doc["gate"].as_str().unwrap_or(PASS)) >= threshold(&a)?;
    match a.format.as_deref() {
        Some("brief") => print!("{}", brief(&doc)),
        Some("md") => print!("{}", report::markdown(&doc)),
        _ => json::emit(&doc),
    }
    if tripped {
        std::process::exit(2);
    }
    Ok(())
}
