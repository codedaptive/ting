//! `go_written_qualifier`: the package qualifier written before a Go name on its line.

use crate::go_spells_bare::go_spells_bare;
use resolve_go_packages::is_go_ident_byte;

/// The qualifier a Go name on `line` is written through (fork `src/resolution/name-matcher.ts:3117-3123`): when the
/// name starts at byte `at`, the identifier ending in the `.` right before it; else, when the line spells the name
/// nowhere bare, the identifier before the first `X.name`. A qualifier is a whole word starting with a letter or `_`,
/// at the line's start or after a character that is neither a word character nor `.`, or after `...` (a variadic
/// `...chunks.Meta` is written through `chunks`).
pub(crate) fn go_written_qualifier<'a>(line: &'a str, at: usize, name: &str) -> Option<&'a str> {
    if line.get(at..).is_some_and(|rest| rest.starts_with(name)) {
        return line[..at].strip_suffix('.').and_then(qualifier_ending);
    }
    if go_spells_bare(line, name) {
        return None;
    }
    let bytes = line.as_bytes();
    line.match_indices(name)
        .filter(|(i, _)| *i > 0 && bytes[i - 1] == b'.' && bytes.get(i + name.len()).is_none_or(|b| !is_go_ident_byte(*b)))
        .find_map(|(i, _)| qualifier_ending(&line[..i - 1]))
}

/// The qualifier `prefix` ends with, under the start rules above: the whole word run before its end, since a word
/// character before it would fail the start rule.
fn qualifier_ending(prefix: &str) -> Option<&str> {
    let start = prefix.trim_end_matches(|c: char| u8::try_from(c).is_ok_and(is_go_ident_byte)).len();
    let (before, word) = prefix.split_at(start);
    let opens = !before.ends_with('.') || before.ends_with("...");
    (opens && word.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')).then_some(word)
}
