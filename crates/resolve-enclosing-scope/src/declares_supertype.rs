//! `declares_supertype`: whether a type's header declares a supertype at all.

use resolve_base_cache::cached_regex::cached_regex;

/// `extends`, `implements` or `with` as a word (JavaScript's ASCII `\b`).
const KEYWORD: &str = r"(?:^|[^0-9A-Za-z_])(?:extends|implements|with)(?:[^0-9A-Za-z_]|$)";

/// A C++ base list's `:` after a name, `>`, `)` or `]`; the fork's `(?!:)` is checked by hand at each match.
const BASE_LIST: &str = r"[0-9A-Za-z_>)\]]\s*:";

/// Whether the type `simple` names a supertype (the fork's `declaresSupertype`, `name-matcher.ts:14474-14481`): an
/// anonymous class (`<…>`) always does, and so does one whose header cannot be read (`None`, the cautious answer);
/// otherwise its header has `extends`, `implements`, `with` or a C++ `:` base list.
pub(crate) fn declares_supertype(simple: &str, header: Option<&str>) -> bool {
    if simple.starts_with('<') {
        return true;
    }
    let Some(header) = header else {
        return true;
    };
    cached_regex(KEYWORD).is_some_and(|re| re.is_match(header))
        || cached_regex(BASE_LIST)
            .is_some_and(|re| re.find_iter(header).any(|m| !header[m.end()..].starts_with(':')))
}
