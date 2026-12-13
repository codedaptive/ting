//! `blank_code_points`: the fork's `[...source]` edit in `blankCTypeKeywordArgs`.

/// `units` with each offset in `blanks` turned to a space, the offset indexing the text's code points rather than
/// its UTF-16 units, as the fork's array of code points does: a surrogate pair is one place (and becomes one
/// space), so after a character outside the BMP every blank lands one character later. An offset past the last
/// code point is left out.
pub(crate) fn blank_code_points(units: &[u16], blanks: &[usize]) -> Vec<u16> {
    // A surrogate pair is one code point; a lone surrogate is one too, as JavaScript spreads it.
    let mut points: Vec<&[u16]> = Vec::new();
    let mut i = 0;
    while i < units.len() {
        let pair = (0xD800..0xDC00).contains(&units[i]) && units.get(i + 1).is_some_and(|u| (0xDC00..0xE000).contains(u));
        let len = if pair { 2 } else { 1 };
        points.push(&units[i..i + len]);
        i += len;
    }
    let space = [u16::from(b' ')];
    for &b in blanks {
        if let Some(p) = points.get_mut(b) {
            *p = &space;
        }
    }
    points.concat()
}
