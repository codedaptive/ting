//! `index_c_macro_renames`: the renames a C or C++ file's object-like macros write.

use std::sync::LazyLock;

use regex::Regex;

/// `#define sds hisds`, with a comment after it or none (fork `RENAME_LINE`, c-macro-renames.ts:41, `\w` spelled
/// ASCII as JavaScript's is).
static RENAME_LINE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r"^[ \t]*#[ \t]*define[ \t]+([A-Za-z_][A-Za-z0-9_]*)[ \t]+([A-Za-z_][A-Za-z0-9_]*)[ \t]*(?:/[/*].*)?\r?$",
    )
    .ok()
});

/// Each macro name `source` defines as another single name, with that name, in source order, found by a search for
/// `define` followed by a space or a tab (not `defined(X)`), since most of a file is no directive (fork `index`,
/// c-macro-renames.ts:44-56, and `RENAME_LINE`'s two names as `cMacroRename` reads them, :96-99). A line holding
/// `define` twice is listed twice.
pub(crate) fn index_c_macro_renames(source: &str) -> Vec<(String, String)> {
    let Some(rename) = RENAME_LINE.as_ref() else {
        return Vec::new();
    };
    let mut renames = Vec::new();
    for (at, _) in source.match_indices("define") {
        if !matches!(source.as_bytes().get(at + 6), Some(b' ' | b'\t')) {
            continue;
        }
        let start = source[..at].rfind('\n').map_or(0, |n| n + 1);
        let end = source[at..].find('\n').map_or(source.len(), |n| at + n);
        if let Some(c) = rename.captures(&source[start..end]) {
            renames.push((c[1].to_owned(), c[2].to_owned()));
        }
    }
    renames
}
