//! `krafter quality languages` — the languages the quality engine actually
//! parses, answered by the engine instead of a hand-written list. `krafter
//! scope` composes this with the contract and red-team tables for the other
//! groups, since those live in their own crates.

pub mod args;

pub use args::Args;

use crate::cmd::{self, Ctx};
use rust_code_analysis::get_language_for_file;
use serde_json::json;
use std::path::Path;

/// Extensions worth asking the engines about. A language appears only when an
/// engine answers for its extension, so a Go claim is measured, not asserted.
const EXTENSIONS: &[&str] = &[
    "rs", "ts", "tsx", "js", "jsx", "mjs", "cjs", "py", "go", "java", "kt", "kts", "c", "h", "cc",
    "cpp", "hpp", "cs", "rb", "php", "scala", "swift", "lua", "ex", "exs", "m", "mm", "vue",
    "svelte", "erl", "hs", "sol", "zig", "groovy", "pl", "r", "jl", "dart", "fs",
];

pub fn run(_a: Args, _ctx: &Ctx) -> anyhow::Result<()> {
    let mut quality: Vec<serde_json::Value> = Vec::new();
    for ext in EXTENSIONS {
        if let Some(lang) = get_language_for_file(Path::new(&format!("f.{ext}"))) {
            quality.push(json!({
                "language": format!("{lang:?}").to_lowercase(),
                "extension": ext,
            }));
        }
    }
    cmd::emit(&json!({
        "command": "languages",
        "schema": "krafter.quality.languages/v1",
        "quality": quality,
    }));
    Ok(())
}
