//! `objc_member_ivars`: the instance variables one line of an ivar block declares.

use std::sync::LazyLock;

use regex::Regex;

use crate::objc_member_type::OBJC_MEMBER_TYPE;

/// An instance variable, alone or listed (fork `OBJC_IVAR_RE`, name-matcher.ts:8487-8488): `OFDictionary *_headers;`,
/// `OFString *_host, *_path;`. Group 1 is the class, group 2 the names.
static IVAR: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(&format!(
        r"^\s*{OBJC_MEMBER_TYPE}\s*((?:(?:_Nullable|_Nonnull|const)\s+)*[A-Za-z0-9_]+(?:\s*,\s*\*\s*(?:(?:_Nullable|_Nonnull|const)\s+)*[A-Za-z0-9_]+)*)\s*;"
    ))
    .ok()
});

/// What a listed name loses before it is a bare name (fork name-matcher.ts:8564).
static MARKS: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"\*|_Nullable|_Nonnull|(?-u:\b)const(?-u:\b)").ok());

/// Fork `/^\w+$/` (name-matcher.ts:8565), `\w` ASCII as in JavaScript.
static WORD: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^[A-Za-z0-9_]+$").ok());

/// The instance variables `line` (an ivar block's text, its braces cut off) declares, as (name, class) in written
/// order (fork name-matcher.ts:8561-8566): each listed name with its `*` and qualifiers dropped, kept only when a
/// bare word is left. Empty when the line declares no ivar.
pub(crate) fn objc_member_ivars(line: &str) -> Vec<(String, String)> {
    let (Some(ivar), Some(marks), Some(word)) = (IVAR.as_ref(), MARKS.as_ref(), WORD.as_ref()) else {
        return Vec::new();
    };
    let Some(c) = ivar.captures(line) else {
        return Vec::new();
    };
    c[2].split(',')
        .map(|name| marks.replace_all(name, "").trim().to_string())
        .filter(|bare| word.is_match(bare))
        .map(|bare| (bare, c[1].to_string()))
        .collect()
}
