//! Change classification: what a signature diff actually changed, and whether
//! that breaks callers in this language. A `detail` code plus a language-aware
//! `breaking` flag, so a Rust parameter rename stops reading as a major break
//! while a Python one still is.

mod lang;
mod modifier;
mod params;
mod shape;

#[cfg(test)]
mod tests;

use serde::Serialize;

/// Why a signature changed. Every code states what a caller would have to do.
#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Detail {
    ParamAddedRequired,
    ParamAddedOptional,
    ParamRemoved,
    ParamRenamed,
    ParamReordered,
    ParamTypeWidened,
    ParamTypeNarrowed,
    ParamTypeChanged,
    ReturnChanged,
    GenericChanged,
    AsyncChanged,
    FieldTypeChanged,
    ModifierChanged,
    BodyOnly,
}

impl Detail {
    /// True when a caller written against the base signature can break.
    pub fn breaking(self, lang: &str) -> bool {
        match self {
            Self::ParamAddedOptional | Self::ParamTypeWidened | Self::BodyOnly => false,
            // Keyword arguments make a rename a call-site break in Python.
            Self::ParamRenamed => lang == "python",
            _ => true,
        }
    }
}

/// Classify one declaration's before/after signature. `lang` is the surface
/// engine's language name.
pub fn classify(before: &str, after: &str, lang: &str) -> Detail {
    let (Some(before), Some(after)) = (shape::parse(before, lang), shape::parse(after, lang))
    else {
        return Detail::ModifierChanged;
    };
    if before.is_async != after.is_async {
        return Detail::AsyncChanged;
    }
    if before.generics != after.generics {
        return Detail::GenericChanged;
    }
    if before.returns != after.returns {
        return Detail::ReturnChanged;
    }
    if before.params == after.params {
        return if before.modifiers == after.modifiers {
            Detail::BodyOnly
        } else {
            Detail::ModifierChanged
        };
    }
    params::classify(&before.params, &after.params, lang)
}
