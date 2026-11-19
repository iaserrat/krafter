//! Stable ids for clone groups, and the comment style each language uses.

/// One id per clone group, keyed on its first member (members are sorted).
pub(super) fn identify(
    groups: &mut [super::model::CloneGroup],
    accepted: &std::collections::BTreeSet<String>,
) {
    let mut seen: std::collections::BTreeMap<String, u32> = Default::default();
    for g in groups.iter_mut() {
        let Some(first) = g.members.first() else {
            continue;
        };
        let super::model::Member {
            path, start_line, ..
        } = first;
        let key = format!("{path}:{start_line}");
        let n = seen.entry(key).or_insert(0);
        g.id = repo::id::make('q', "CLONE", path, "", *n);
        g.accepted = accepted.contains(&g.id);
        *n += 1;
    }
}

pub(super) fn comment_style(lang: &str) -> super::token::CommentStyle {
    match lang {
        "Python" | "Ruby" => super::token::CommentStyle::Hash,
        _ => super::token::CommentStyle::Slash,
    }
}
