//! `go_spells_bare`: whether a line spells a Go name with no qualifier before it.

use resolve_base_text::is_word_byte;

/// Whether `line` holds `name` as a whole word that no word character or `.` precedes (fork
/// `` new RegExp(`(?<![\\w.])${name}\\b`) ``, `src/resolution/name-matcher.ts:3123` and `4492`, whose `\w` is ASCII).
pub(crate) fn go_spells_bare(line: &str, name: &str) -> bool {
    let bytes = line.as_bytes();
    line.match_indices(name).any(|(i, _)| {
        let opens = i.checked_sub(1).is_none_or(|p| !is_word_byte(bytes[p]) && bytes[p] != b'.');
        opens && bytes.get(i + name.len()).is_none_or(|b| !is_word_byte(*b))
    })
}
