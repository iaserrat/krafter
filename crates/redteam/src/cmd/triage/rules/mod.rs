//! The static rules triage applies: one table, one regex per rule, no parser per
//! framework. A framework this table does not name lands in `unmeasured`.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Route,
    Guard,
    Sink,
    Exposure,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Route => "entry_point",
            Self::Guard => "trust_boundary",
            Self::Sink => "sink",
            Self::Exposure => "data_exposure",
        }
    }
}

pub struct Rule {
    pub kind: Kind,
    pub framework: &'static str,
    pub pattern: &'static str,
    /// Capture group holding the route path (Route kind only).
    pub route_group: Option<usize>,
    /// Capture group holding the HTTP method; inferred from the match otherwise.
    pub method_group: Option<usize>,
    /// Only apply to files whose name ends with this.
    pub file_suffix: Option<&'static str>,
}

pub(super) const RUST: &str = "Rust";
pub(super) const JS: &str = "JavaScript";
pub(super) const PY: &str = "Python";
pub(super) const GO: &str = "Go";

pub struct Language {
    pub name: &'static str,
    pub exts: &'static [&'static str],
    pub rules: &'static [Rule],
}

mod go;
mod js;
mod php;
mod py;
mod rust;

/// Every language the triage table reads, one file each.
pub const LANGUAGES: &[Language] = &[
    rust::LANGUAGE,
    js::LANGUAGE,
    py::LANGUAGE,
    go::LANGUAGE,
    php::LANGUAGE,
];

/// A test file's routes are not the app's routes.
pub fn is_test_path(path: &str) -> bool {
    [
        "/tests/", "/test/", "_test.go", "tests.rs", ".test.js", ".test.ts", ".spec.js", ".spec.ts",
    ]
    .iter()
    .any(|needle| path.contains(needle))
}

pub fn language_for(path: &str) -> Option<&'static Language> {
    let ext = path.rsplit('.').next()?;
    LANGUAGES.iter().find(|l| l.exts.contains(&ext))
}

pub fn applies(rule: &Rule, path: &str) -> bool {
    rule.file_suffix.is_none_or(|s| path.ends_with(s))
}
