mod client;
mod guard;
mod request;
mod response;
mod send;
mod status;
mod url;

pub use client::{HttpOpts, build_client};
pub use guard::guard_target;
pub use request::{RequestBody, RequestHeader, RequestSpec, pct_bytes};
pub use response::{NO_SNIPPET_LEN, Outcome, RAW_CAP, find_header, header_str};
pub use send::send_once;
pub use status::{NOT_FOUND, is_denied, is_success, reached_operation, status_class};
pub use url::resolve_url;

#[cfg(test)]
mod tests;
