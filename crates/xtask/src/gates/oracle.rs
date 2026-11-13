//! Every red-team detection probe must prove its oracle CLEARS a safe input (a
//! negative control), not only that it flags a vulnerable one.
use super::Gate;
use regex::{Regex, RegexBuilder};
use std::path::Path;

const DETECTION: &[&str] = &[
    "sweep", "bopla", "matrix", "race", "timing", "cors", "gql", "headers", "discover", "params",
    "smuggle", "jwt",
];
/// A recognizable "safe input was cleared / no finding / inconclusive" assertion.
const NEG: &str = r"safe|cleared|no candidate|not observed|no .* observed|inconclusive|no race|no function|HEADERS ERROR|not_flag|does_not|do_not|must not|must_not|is_empty|is_null|== ?false|!= ?true|BLOCKED|denied|not .*contains|!issues|no broad";

pub const GATE: Gate = Gate {
    message: "oracle-coverage violation: each detection probe needs a safe-clear test",
    run,
};

fn run(root: &Path) -> Vec<String> {
    let test_attr = Regex::new(r"#\[test\]").expect("valid pattern");
    let neg = RegexBuilder::new(NEG)
        .case_insensitive(true)
        .build()
        .expect("valid pattern");
    let mut out = Vec::new();
    for probe in DETECTION {
        let integration = format!("crates/krafter/tests/red_team/{probe}.rs");
        let unit = format!("crates/redteam/src/cmd/{probe}/tests.rs");
        let text: String = [&integration, &unit]
            .iter()
            .filter_map(|p| std::fs::read_to_string(root.join(p)).ok())
            .collect();
        if text.is_empty() {
            out.push(format!(
                "'{probe}' has no test file ({integration} or {unit})"
            ));
        } else if !test_attr.is_match(&text) {
            out.push(format!("'{probe}' has no #[test]"));
        } else if !neg.is_match(&text) {
            out.push(format!(
                "'{probe}' has no safe-clear / negative-control assertion"
            ));
        }
    }
    out
}
