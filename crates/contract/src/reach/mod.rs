//! Public reachability: a symbol is public when a caller outside the package can
//! name it, which is the export chain, not the declaration alone. `pub` inside a
//! private module is not public; `pub use` of a private item is.

mod lang;
mod names;
mod rust;
mod web;

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Which files a package's entry points export, and through which import.
pub struct Reach {
    /// False when no export chain could be read: then nothing is hidden.
    pub known: bool,
    /// File path to the export that makes it public (`path:line`), or absent.
    exported: BTreeMap<String, String>,
    /// Names re-exported by an exported file: `pub use a::Thing` makes `Thing`
    /// public even where it is declared private.
    reexported: BTreeSet<String>,
}

impl Reach {
    pub fn is_public(&self, path: &str, name: &str) -> bool {
        !self.known || self.exported.contains_key(path) || self.reexported.contains(name)
    }

    pub fn via(&self, path: &str) -> Option<&String> {
        self.exported.get(path)
    }
}

/// Compute the reachability for the repository's language, from the manifests
/// and entry points. An unknown shape exports everything it can see: claiming
/// "not public" without a chain would hide real breaks.
pub fn compute(repo: &Path) -> Reach {
    let mut reach = Reach {
        known: false,
        exported: BTreeMap::new(),
        reexported: BTreeSet::new(),
    };
    if repo.join("Cargo.toml").exists() {
        rust::walk(repo, &mut reach);
    } else if repo.join("package.json").exists() {
        web::walk(repo, &mut reach);
    } else if repo.join("go.mod").exists() {
        lang::go(repo, &mut reach);
    } else if repo.join("pyproject.toml").exists() {
        lang::python(repo, &mut reach);
    }
    reach
}

/// A file's path relative to the repository, as the exported map keys it.
pub(super) fn relative(repo: &Path, path: &Path) -> String {
    path.strip_prefix(repo)
        .unwrap_or(path)
        .to_string_lossy()
        .to_string()
}

/// The first entry point of a crate directory that exists.
pub(super) fn root_file(dir: &Path) -> Option<PathBuf> {
    ["src/lib.rs", "src/main.rs"]
        .iter()
        .map(|p| dir.join(p))
        .find(|p| p.exists())
}
