//! Parameter lists: which parameter change it was, from the two lists.

use super::Detail;
use super::lang::{dynamic, optional};
use super::shape::Param;

pub(super) fn classify(before: &[Param], after: &[Param], lang: &str) -> Detail {
    let renamed = before.len() == after.len()
        && before.iter().all(|b| after.iter().any(|a| a.ty == b.ty))
        && before.iter().zip(after).any(|(b, a)| b.name != a.name);
    if renamed {
        return Detail::ParamRenamed;
    }
    let retyped =
        before.len() == after.len() && before.iter().zip(after).any(|(b, a)| b.ty != a.ty);
    if retyped {
        let narrowed = before
            .iter()
            .zip(after)
            .all(|(b, a)| b.ty == a.ty || (dynamic(&b.ty, lang) && !dynamic(&a.ty, lang)));
        let widened = before
            .iter()
            .zip(after)
            .all(|(b, a)| b.ty == a.ty || (!dynamic(&b.ty, lang) && dynamic(&a.ty, lang)));
        return match (narrowed, widened) {
            (true, _) => Detail::ParamTypeNarrowed,
            (_, true) => Detail::ParamTypeWidened,
            _ => Detail::ParamTypeChanged,
        };
    }
    if after.len() > before.len() {
        let added = &after[before.len()..];
        return if added.iter().all(|p| p.optional) {
            Detail::ParamAddedOptional
        } else {
            Detail::ParamAddedRequired
        };
    }
    if after.len() < before.len() {
        return Detail::ParamRemoved;
    }
    if before.iter().map(|p| &p.ty).eq(after.iter().map(|p| &p.ty)) {
        return Detail::ParamReordered;
    }
    Detail::ParamTypeChanged
}

/// The parameters of a declaration's parenthesised body.
pub(super) fn of(body: &str, lang: &str) -> Vec<Param> {
    split(body)
        .into_iter()
        .filter(|p| !p.is_empty() && p != "self" && p != "&self")
        .map(|p| {
            match p.split_once(':') {
                Some((name, ty)) => {
                    let raw = name.trim().trim_start_matches("...");
                    let ty = ty.trim().to_string();
                    Param {
                        name: raw.trim_end_matches('?').to_string(),
                        optional: raw.ends_with('?') || optional(&ty, lang),
                        ty,
                    }
                }
                None => Param {
                    // Untyped (JS/Go variadic/Python default): the whole token is
                    // the type, and a default makes it optional.
                    optional: optional(&p, lang) || p.contains('='),
                    ty: p.clone(),
                    name: p,
                },
            }
        })
        .collect()
}

/// Split on top-level commas only, so `HashMap<K, V>` stays one parameter.
fn split(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut current = String::new();
    for c in text.chars() {
        match c {
            '(' | '<' | '[' | '{' => depth += 1,
            ')' | '>' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                out.push(current.trim().to_string());
                current.clear();
                continue;
            }
            _ => {}
        }
        current.push(c);
    }
    out.push(current.trim().to_string());
    out
}
