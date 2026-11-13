use super::model::Injector;
use crate::http;

impl Injector {
    pub fn guard_setup(&self) -> anyhow::Result<()> {
        match self {
            Self::Url {
                prefix,
                suffix,
                safety,
                ..
            } => http::guard_target(
                &format!("{prefix}x{suffix}"),
                safety.allow_remote,
                &safety.allow_hosts,
            ),
            Self::Header { url, safety, .. }
            | Self::Body { url, safety, .. }
            | Self::Multipart { url, safety, .. } => {
                http::guard_target(url, safety.allow_remote, &safety.allow_hosts)
            }
        }
    }

    pub fn guard_rendered(&self, url: &str) -> bool {
        match self {
            Self::Url { safety, .. } => {
                http::guard_target(url, safety.allow_remote, &safety.allow_hosts).is_ok()
            }
            _ => true,
        }
    }
}
