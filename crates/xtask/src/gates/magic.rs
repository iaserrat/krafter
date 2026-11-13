//! No magic literals in production: clap defaults, take/skip/truncate caps and
//! numeric ranges become named constants. Red-team has its own literal set.
use super::{Gate, MEASURE_SRC, REDTEAM_SRC, any_line, grep, production_files};
use regex::Regex;
use std::path::Path;

const MEASURE: &str = r#"default_value_t[[:space:]]*=[[:space:]]*[0-9]|default_value[[:space:]]*=[[:space:]]*"[0-9]|\.(take|skip|truncate|nth)\([[:space:]]*[0-9]+\)|[0-9]{3}\.\.[0-9]{3}"#;
const REDTEAM: &str = r#"send_once\(.*,[[:space:]]*0\)|default_value_t[[:space:]]*=[[:space:]]*[0-9]|default_value[[:space:]]*=[[:space:]]*"(GET|POST|query|auto|127|GET,POST)|\.take\([[:space:]]*[0-9]+\)|[0-9]{3}\.\.[0-9]{3}|rng\.below\([[:space:]]*[0-9]+\)"#;

pub const GATE: Gate = Gate {
    message: "magic literal violation: move production literals into named constants",
    run,
};

fn run(root: &Path) -> Vec<String> {
    let measure = Regex::new(MEASURE).expect("valid pattern");
    let redteam = Regex::new(REDTEAM).expect("valid pattern");
    let mut out = grep(
        root,
        &production_files(root, MEASURE_SRC),
        &measure,
        any_line,
    );
    out.extend(grep(
        root,
        &production_files(root, &[REDTEAM_SRC]),
        &redteam,
        any_line,
    ));
    out
}
