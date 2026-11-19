//! What the package is (library, service, application) and whether its declared
//! version bump covers the contract change. Reads the manifests already in the
//! repository; no registry, no network.

mod detect;
mod entry;
mod manifest;
mod version;
mod workspace;

#[cfg(test)]
mod tests;

pub use detect::package;
pub use manifest::{read, tool_for, version_in};
pub use version::{bump, version_check};

pub const OK: &str = "OK";
pub const INSUFFICIENT: &str = "INSUFFICIENT";
pub const NOT_APPLICABLE: &str = "NOT_APPLICABLE";

pub const LIBRARY: &str = "library";
pub const SERVICE: &str = "service";
pub const APPLICATION: &str = "application";

/// A service ships a server entry point or a wire contract; a library publishes
/// a package; everything else is an application.
const SERVICE_HINTS: &[&str] = &[
    "docker-compose.yml",
    "docker-compose.yaml",
    "openapi.yaml",
    "openapi.json",
    "openapi.yml",
    "proto",
    "src/main.rs",
    "cmd/server",
    "server.py",
    "app.py",
];
/// The manifest facts `scope`, `check` and the version gate all read.
pub struct Package {
    pub kind: &'static str,
    pub name: String,
    pub manifest: Option<String>,
    /// Packaging tool of the manifest: `cargo`, `npm`, `python`, `go`.
    pub tool: &'static str,
    pub published: bool,
    pub base_version: Option<String>,
    pub head_version: Option<String>,
    pub entry_points: Vec<String>,
}
