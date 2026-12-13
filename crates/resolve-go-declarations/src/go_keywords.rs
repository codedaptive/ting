//! `go_keywords`: where a Go keyword stands on its own.

use resolve_go_packages::is_go_ident_byte;

/// The offsets of `keyword` in `code` where no identifier byte or `.` comes before it and no identifier byte after:
/// the fork's `/(?<![\w.])keyword\b/g` (`src/resolution/name-matcher.ts:3502, 3518`). `x.func` and `myvar` are not it.
pub(crate) fn go_keywords(code: &str, keyword: &str) -> Vec<usize> {
    let bytes = code.as_bytes();
    code.match_indices(keyword)
        .map(|(at, _)| at)
        .filter(|&at| {
            let before = at.checked_sub(1).map(|p| bytes[p]);
            let after = bytes.get(at + keyword.len()).copied();
            !before.is_some_and(|c| is_go_ident_byte(c) || c == b'.') && !after.is_some_and(is_go_ident_byte)
        })
        .collect()
}
