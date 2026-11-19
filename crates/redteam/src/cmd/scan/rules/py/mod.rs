//! Py rules: sources, the handler boundary, and the two rule
//! tables (flow-required sinks, then line-level findings).

mod config;
mod destination;
mod interpreter;
mod transport;

use super::{Family, Lang};

pub(super) const LANG: Lang = Lang {
    family: Family::Py,
    exts: &[r#"py"#],
    boundary: r#"^\s*(?:async\s+)?def |^class "#,
    sources: &[
        r#"request\.(?:args|form|json|values|GET|POST|data|files|headers)"#,
        r#"event\[|event\.get\("#,
        r#"flask\.request"#,
    ],
    groups: &[
        config::RULES,
        transport::RULES,
        interpreter::RULES,
        destination::RULES,
    ],
};
