//! The request every probe starts from: the URL resolved against the configured
//! base, headers parsed, and the local-only guard applied.

use crate::config::Ctx;
use crate::http::{self, RequestSpec};
use crate::util;

/// local-only guard.
pub fn base_spec(
    ctx: &Ctx,
    method: &str,
    url: &str,
    headers: &[String],
    body: Option<String>,
) -> anyhow::Result<RequestSpec> {
    let resolved = http::resolve_url(ctx.base_url.as_deref(), url)?;
    http::guard_target(&resolved, ctx.allow_remote, &ctx.allow_hosts)?;
    Ok(RequestSpec::new(method, resolved)
        .with_text_headers(&util::parse_headers(headers))
        .with_body(body))
}
