//! `go_type_text_end`: where a Go type written in text ends.

use std::sync::LazyLock;

use regex::Regex;

use crate::go_closing_bracket::go_closing_bracket;
use crate::go_is_slice_index::go_is_slice_index;
use resolve_go_declarations::go_window;

/// `map[`, read within 8 bytes (fork line 27788).
static MAP: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^map\s*\[").ok());
/// `struct{` or `interface{`, read within 16 bytes (fork line 27793).
static LITERAL: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^(?:struct|interface)\s*\{").ok());
/// A name or a qualified name (fork line 27798).
static NAME: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z_][A-Za-z0-9_]*(?:\s*\.\s*[A-Za-z_][A-Za-z0-9_]*)?").ok());

/// The end of the Go type written at byte `i` of `s` (`[]*model.Item`, `map[string]T`, `pkg.T[int]`, `struct{…}`),
/// leading blanks skipped, or `None` when none starts there (fork `goTypeTextEnd`,
/// `src/resolution/name-matcher.ts:27776-27807`, which says -1). A function or channel type isn't read, and neither
/// is `range`, `make`, `new` or `append`; a name's `[…]` holding slice bounds is no type argument list.
pub fn go_type_text_end(s: &str, mut i: usize) -> Option<usize> {
    let bytes = s.as_bytes();
    while matches!(bytes.get(i), Some(b' ' | b'\t')) {
        i += 1;
    }
    match bytes.get(i) {
        Some(b'*') => return go_type_text_end(s, i + 1),
        Some(b'[') => return go_type_text_end(s, go_closing_bracket(s, i)? + 1),
        _ => {}
    }
    if let Some(map) = MAP.as_ref().and_then(|re| re.find(go_window(s, i, i + 8))) {
        return go_type_text_end(s, go_closing_bracket(s, i + map.end() - 1)? + 1);
    }
    if let Some(literal) = LITERAL.as_ref().and_then(|re| re.find(go_window(s, i, i + 16))) {
        return Some(go_closing_bracket(s, i + literal.end() - 1)? + 1);
    }
    let name = NAME.as_ref()?.find(s.get(i..)?)?;
    if matches!(name.as_str(), "func" | "chan" | "range" | "make" | "new" | "append") {
        return None;
    }
    let mut end = i + name.end();
    // Type arguments: `List[T]`.
    if bytes.get(end) == Some(&b'[') {
        if let Some(close) = go_closing_bracket(s, end).filter(|&c| c > end && !go_is_slice_index(&s[end + 1..c])) {
            end = close + 1;
        }
    }
    Some(end)
}
