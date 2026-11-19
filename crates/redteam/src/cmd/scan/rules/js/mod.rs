//! Js rules: sources, the handler boundary, and the two rule
//! tables (flow-required sinks, then line-level findings).

mod config;
mod destination;
mod interpreter;
mod transport;

use super::{Family, Lang};

pub(super) const LANG: Lang = Lang {
    family: Family::Js,
    exts: &[r#"js"#, r#"jsx"#, r#"ts"#, r#"tsx"#, r#"mjs"#, r#"cjs"#],
    boundary: r#"^(?:export\s+)?(?:async\s+)?function\b|^\s*(?:app|router|server|fastify)\.(?:get|post|put|patch|delete|all|use)\(|^\s*@\w+\("#,
    sources: &[
        r#"req\.(?:query|body|params|headers|cookies)"#,
        r#"request\.(?:body|query|params)"#,
        r#"ctx\.request"#,
        r#"event\.(?:body|queryStringParameters)"#,
        r#"searchParams\.get\("#,
    ],
    groups: &[
        config::RULES,
        transport::RULES,
        interpreter::RULES,
        destination::RULES,
    ],
};
