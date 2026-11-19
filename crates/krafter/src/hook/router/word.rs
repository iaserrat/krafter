//! Whole-word matching, plural `s` allowed ("branch"/"branches").

pub(super) fn has_word(text: &str, word: &str) -> bool {
    let bytes = text.as_bytes();
    let mut from = 0;
    while let Some(at) = text[from..].find(word) {
        let start = from + at;
        let end = start + word.len();
        let before_ok = start == 0 || !bytes[start - 1].is_ascii_alphanumeric();
        let after = bytes.get(end).copied().unwrap_or(b' ');
        let after_ok = !after.is_ascii_alphanumeric()
            || after == b's' && {
                let next = bytes.get(end + 1).copied().unwrap_or(b' ');
                !next.is_ascii_alphanumeric()
            };
        if before_ok && after_ok {
            return true;
        }
        from = end;
    }
    false
}
