//! Rs rules: sources, the handler boundary, and the two rule
//! tables (flow-required sinks, then line-level findings).

mod config;
mod destination;
mod interpreter;
mod transport;

use super::{Family, Lang};

pub(super) const LANG: Lang = Lang {
    family: Family::Rs,
    exts: &[r#"rs"#],
    boundary: r#"^\s*(?:pub\s+)?(?:async\s+)?fn "#,
    sources: &[
        r#"Query<|Json<|Path<|Form<|web::Query|web::Json|web::Path|axum::extract\.query\(\)|\.body\(\)|\.param\("#,
        r#"env::args|args_os\(\)"#,
    ],
    groups: &[
        config::RULES,
        transport::RULES,
        interpreter::RULES,
        destination::RULES,
    ],
};
