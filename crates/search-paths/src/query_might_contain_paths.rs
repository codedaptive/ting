//! `query_might_contain_paths`: the fork's `queryMightContainPaths` (query-paths.ts).

use std::sync::OnceLock;

use regex::Regex;

use shared_text::is_js_whitespace;

/// Extensions cap at 8 characters, which keeps `Class.method` spans (`app.isPackaged`) out.
const MAX_EXTENSION_CHARS: usize = 8;

/// A cheap gate before fetching the indexed file list: whether `query` has a slash or backslash, a dot-extension
/// tail (`.` + an ASCII letter + up to 7 ASCII letters or digits, then whitespace, one of ``, ; : ) ] ' " ` `` or
/// the end), or a kebab word (`background-image-table`) bounded by characters that are neither `-` nor ASCII word
/// characters, so `--flags` and `snake_with-dash` hybrids do not open it.
pub fn query_might_contain_paths(query: &str) -> bool {
    query.contains(['/', '\\']) || has_extension_tail(query) || has_kebab_word(query)
}

/// The fork's `/\.[A-Za-z][A-Za-z0-9]{0,7}(?=[\s,;:)\]'"`]|$)/`: after the letter, the alphanumeric run must end
/// within the cap, since a longer run leaves an alphanumeric where the lookahead looks.
fn has_extension_tail(query: &str) -> bool {
    let chars: Vec<char> = query.chars().collect();
    (0..chars.len()).any(|i| {
        if chars[i] != '.' || !chars.get(i + 1).is_some_and(|c| c.is_ascii_alphabetic()) {
            return false;
        }
        let run = chars[i + 1..]
            .iter()
            .take_while(|c| c.is_ascii_alphanumeric())
            .count();
        run <= MAX_EXTENSION_CHARS
            && chars.get(i + 1 + run).map_or(true, |&c| {
                is_js_whitespace(c) || matches!(c, ',' | ';' | ':' | ')' | ']' | '\'' | '"' | '`')
            })
    })
}

/// The fork's `/(?:^|[^-\w])[A-Za-z0-9]+(?:-[A-Za-z0-9]+)+(?=[^-\w]|$)/`: the match is bounded on both sides by a
/// non-`[-\w]` character or an edge, so it is a whole run of `[-\w]` characters, which must be a kebab word.
fn has_kebab_word(query: &str) -> bool {
    static KEBAB: OnceLock<Regex> = OnceLock::new();
    let kebab =
        KEBAB.get_or_init(|| Regex::new(r"^[A-Za-z0-9]+(?:-[A-Za-z0-9]+)+$").expect("valid regex"));
    query
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
        .any(|run| kebab.is_match(run))
}
