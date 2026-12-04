//! No `.rs` file under `crates/` (src and tests alike) may exceed `MAX_LOC`
//! lines: a growing file is the signal to split it.
use super::{Gate, rust_files};
use std::path::Path;

const MAX_LOC: usize = 400;

pub const GATE: Gate = Gate {
    message: "LOC violation: split files over 400 lines",
    run,
};

fn run(root: &Path) -> Vec<String> {
    rust_files(root, "crates")
        .into_iter()
        .filter_map(|rel| {
            let text = std::fs::read(root.join(&rel)).ok()?;
            // Newline count, so the number matches `wc -l`.
            let lines = text.iter().filter(|b| **b == b'\n').count();
            (lines > MAX_LOC).then(|| format!("{} has {lines} lines", rel.display()))
        })
        .collect()
}
