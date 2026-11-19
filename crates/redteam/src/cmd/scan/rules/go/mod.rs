//! Go rules: sources, the handler boundary, and the two rule
//! tables (flow-required sinks, then line-level findings).

mod config;
mod destination;
mod interpreter;
mod transport;

use super::{Family, Lang};

pub(super) const LANG: Lang = Lang {
    family: Family::Go,
    exts: &[r#"go"#],
    boundary: r#"^func "#,
    sources: &[
        r#"r\.URL\.Query\(\)|r\.FormValue\(|r\.PostFormValue\("#,
        r#"c\.(?:Query|Param|PostForm|Bind|ShouldBind)\(|ctx\.(?:Query|Param)\("#,
    ],
    groups: &[
        config::RULES,
        transport::RULES,
        interpreter::RULES,
        destination::RULES,
    ],
};
