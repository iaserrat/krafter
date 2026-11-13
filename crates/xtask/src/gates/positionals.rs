//! No positional contracts in production: no tuple field access (`foo.0`), no
//! tuple type aliases, no multi-value tuple returns. Return named structs.
use super::{Gate, MEASURE_SRC, REDTEAM_SRC, any_line, grep, production_files};
use regex::Regex;
use std::path::Path;

/// The leading `[)A-Za-z_]` excludes float literals like `0.0`.
const MEASURE_FIELD: &str = r"[)A-Za-z_]\.[0-9]+\b";
/// Red-team's looser form, with constants and string lines filtered out.
const REDTEAM_FIELD: &str = r"\.[0-9]\b";
const SIGNATURE: &str = r"type .* = \(|-> \([^)]*,[^)]*\)";

pub const GATE: Gate = Gate {
    message: "positional contract violation: use named structs instead of tuple fields/signatures",
    run,
};

fn run(root: &Path) -> Vec<String> {
    let measure = production_files(root, MEASURE_SRC);
    let redteam = production_files(root, &[REDTEAM_SRC]);
    let field = Regex::new(MEASURE_FIELD).expect("valid pattern");
    let loose = Regex::new(REDTEAM_FIELD).expect("valid pattern");
    let signature = Regex::new(SIGNATURE).expect("valid pattern");
    let mut out = grep(root, &measure, &field, any_line);
    out.extend(grep(root, &redteam, &loose, |l| {
        !l.contains("const ") && !l.contains('"')
    }));
    let all: Vec<_> = measure.into_iter().chain(redteam).collect();
    out.extend(grep(root, &all, &signature, any_line));
    out
}
