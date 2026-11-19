//! Php rules: sources, the handler boundary, and the two rule
//! tables (flow-required sinks, then line-level findings).

mod config;
mod destination;
mod interpreter;
mod transport;

use super::{Family, Lang};

pub(super) const LANG: Lang = Lang {
    family: Family::Php,
    exts: &[r#"php"#, r#"phtml"#, r#"php5"#],
    boundary: r#"^\s*(?:final\s+|abstract\s+)?(?:public\s+|protected\s+|private\s+|static\s+)*function\s+\w+"#,
    sources: &[
        r#"\$_GET|\$_POST|\$_REQUEST|\$_COOKIE|\$_FILES|\$_SERVER"#,
        r#"filter_input\("#,
        r#"php://input"#,
        r#"\$request->|request\(\)|Input::get|get_query_var\("#,
    ],
    groups: &[
        config::RULES,
        transport::RULES,
        interpreter::RULES,
        destination::RULES,
    ],
};
