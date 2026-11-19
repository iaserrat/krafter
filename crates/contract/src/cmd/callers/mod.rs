//! `krafter contract callers --symbol <name>` — every call site of a symbol the
//! change touched, so a break can be sized before it is argued about. A match
//! is `resolved` when the file imports the name or declares it; a bare name
//! match elsewhere is listed with `resolved: false` rather than dropped.

pub mod args;
mod sites;

#[cfg(test)]
mod tests;

pub use args::Args;

use crate::cmd::{self, Ctx};
use serde_json::json;

/// Extensions worth reading for a call site.
const SOURCE_EXTS: &[&str] = &["rs", "ts", "tsx", "js", "jsx", "mjs", "cjs", "py", "go"];

pub fn run(a: Args, ctx: &Ctx) -> anyhow::Result<()> {
    let name = a.symbol.trim().to_string();
    if name.is_empty() {
        anyhow::bail!("callers --symbol <qualified name>");
    }
    let listing = repo::git(&ctx.repo, &["ls-files"])?;
    let mut callers = Vec::new();
    let mut files = 0usize;
    for path in listing.lines() {
        let ext = path.rsplit('.').next().unwrap_or_default();
        if !SOURCE_EXTS.contains(&ext) {
            continue;
        }
        let Some(bytes) = repo::source::read_source(&ctx.repo.join(path)) else {
            continue;
        };
        files += 1;
        let text = String::from_utf8_lossy(&bytes);
        let resolved = sites::imports_name(&text, &name) || sites::declares_symbol(&text, &name);
        for (index, line) in text.lines().enumerate() {
            if !sites::mentions(line, &name) {
                continue;
            }
            callers.push(json!({
                "path": path,
                "line": index + 1,
                "kind": sites::kind_of(line, &name),
                "resolved": resolved,
            }));
        }
    }
    cmd::emit(&json!({
        "command": "callers",
        "schema": "krafter.contract.callers/v1",
        "symbol": name,
        "files_scanned": files,
        "callers": callers,
    }));
    Ok(())
}
