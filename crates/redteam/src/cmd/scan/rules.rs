//! Code-level vulnerability patterns. Each rule names a sink, the dynamic probe
//! that can confirm it, and its CWE. A sink with no reachable input is not a
//! finding: the sink rules require a tainted argument (see `taint.rs`).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Taint {
    Required,
    Optional,
    None,
}

pub struct Rule {
    pub class: &'static str,
    pub cwe: &'static str,
    pub severity: &'static str,
    /// Matches the dangerous call.
    pub sink: &'static str,
    /// A match on the same statement clears the finding (parameterisation,
    /// argument-array form, an allowlist call). Empty: no clearing pattern.
    pub safe: &'static str,
    pub taint: Taint,
    /// The probe from references/probes.md that turns this into proof.
    pub probe: &'static str,
}

/// How input is bound to a name in this language: the step before any assignment.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Family {
    Js,
    Py,
    Go,
    Rs,
    Php,
}

pub struct Lang {
    pub family: Family,
    pub exts: &'static [&'static str],
    /// A line that starts a new function or handler: the taint window stops here,
    /// so a variable in one handler never taints a sink in another.
    pub boundary: &'static str,
    /// Request-input patterns: a variable assigned from one of these is tainted.
    pub sources: &'static [&'static str],
    /// Rules grouped by what the finding needs: a reachable source, or the line
    /// alone. The order inside a group is the order they are reported in.
    pub groups: &'static [&'static [Rule]],
}

impl Lang {
    pub fn rules(&self) -> impl Iterator<Item = &'static Rule> + '_ {
        self.groups.iter().flat_map(|group| group.iter())
    }
}

mod describe;
mod go;
mod js;
mod paths;
mod php;
mod py;
mod rs;

/// Every language the static rules read: one table per language file.
pub const LANGS: &[Lang] = &[js::LANG, py::LANG, rs::LANG, go::LANG, php::LANG];

pub use describe::describe;
pub use paths::{is_generated_path, is_test_path};

pub fn lang_for(path: &str) -> Option<&'static Lang> {
    let ext = path.rsplit('.').next()?;
    LANGS.iter().find(|l| l.exts.contains(&ext))
}
