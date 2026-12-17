//! `opens_tag`: whether a `<Name` opens a JSX tag (4fdda779 callback-synthesizer.ts:2248-2260).

use shared_text::is_js_whitespace as is_js_space;

use crate::byte_at::byte_at;
use crate::is_id_char::is_id_char;
use crate::pos::pos;

/// Whether the `<Name` at byte `at` opens a JSX tag. A type argument list follows its type's name directly —
/// `useState<User>()`, `Array<Item>`, the `<Document>` of `<PaginatedList<Document>` — and a tag never does,
/// short of a `return` written up against it. A generic arrow function's type parameters read like a tag but
/// constrain theirs: `<Entry extends BaseEntity>({ data }) =>`.
pub fn opens_tag(src: &str, at: usize, name: &str) -> bool {
    if extends_follows(src, at + 1 + name.len()) {
        return false;
    }
    !is_id_char(byte_at(src, pos(at) - 1)) || return_before(src.as_bytes(), at)
}

/// `/^\s+extends\s/` over the 40 chars from `end`.
fn extends_follows(src: &str, end: usize) -> bool {
    let rest = src.get(end..).unwrap_or("");
    let window = rest.char_indices().nth(40).map_or(rest, |(i, _)| &rest[..i]);
    let after_space = window.trim_start_matches(is_js_space);
    after_space.len() < window.len()
        && after_space
            .strip_prefix("extends")
            .and_then(|tail| tail.chars().next())
            .is_some_and(is_js_space)
}

/// `/\breturn$/` over the 7 bytes before `at`: `return<Card />`.
fn return_before(bytes: &[u8], at: usize) -> bool {
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    at >= 6 && &bytes[at - 6..at] == b"return" && (at == 6 || !word(bytes[at - 7]))
}
