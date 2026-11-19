//! Per-file public-contract surface. The base primitive: `assess` is this
//! extraction applied across two git refs and diffed.

pub mod args;
pub use args::Args;

use crate::cmd::{self, Ctx};
use crate::surface;
use repo::Side;
use serde_json::json;

const SKIPPED: &str = "skipped";

pub fn run(a: Args, ctx: &Ctx) -> anyhow::Result<()> {
    let side = match &a.rev {
        Some(rev) => Side::Rev(rev.clone()),
        None => ctx.scope.after_side(),
    };
    let mut files = Vec::new();
    for p in &a.paths {
        match side.read(&ctx.repo, p) {
            Some(bytes) => files.push(surface::extract(std::path::Path::new(p), bytes)),
            None => files.push(cmd::unread(p, SKIPPED)),
        }
    }
    let unmeasured = files
        .iter()
        .filter(|f| !f.parse_ok || !f.vis_supported)
        .count();
    cmd::emit(&json!({
        "command": "surface",
        "schema": "krafter.contract.surface/v2",
        "rev": a.rev,
        "files": files,
        "unmeasured": unmeasured,
    }));
    Ok(())
}
