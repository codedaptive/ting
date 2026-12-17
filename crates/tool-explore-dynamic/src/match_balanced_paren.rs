//! Bounded Python getattr argument scan over comment/string-blanked text.
pub(super) fn match_balanced_paren(text: &str, open: usize) -> Option<usize> {
    let tail = text.get(open..)?;
    if !tail.starts_with('(') {
        return None;
    }
    // A malformed or huge argument list is not enough evidence to announce a dispatch site.
    let tail = ::shared_text::utf16_prefix(tail, 300);
    let mut depth = 0usize;
    for (offset, ch) in tail.char_indices() {
        if ch == '(' {
            depth += 1;
        } else if ch == ')' {
            depth = depth.checked_sub(1)?;
            if depth == 0 {
                return Some(open + offset);
            }
        }
    }
    None
}
