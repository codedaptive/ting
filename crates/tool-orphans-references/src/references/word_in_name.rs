//! `word_in_name`: the symbol's name as a whole word inside a test's name (server spec rule 59, `test-name`).

use tool_orphans_mentions::is_ident_char;
use super::utf16_len::utf16_len;

/// The UTF-16 offsets `(start, end)` within `test_name` of the first occurrence of `name`, same case, with neither a
/// letter nor a digit right before or right after it; None when there is none. `_`, `$` and the ends of the name are
/// boundaries; a change of case is not one (`TestGet` does not hold `Get`).
pub fn word_in_name(test_name: &str, name: &str) -> Option<(u32, u32)> {
    let letter_or_digit = |c: Option<char>| c.is_some_and(|c| is_ident_char(c) && c != '_' && c != '$');
    let (at, _) = test_name.match_indices(name).find(|&(at, _)| {
        !letter_or_digit(test_name[..at].chars().next_back())
            && !letter_or_digit(test_name[at + name.len()..].chars().next())
    })?;
    let start = utf16_len(&test_name[..at]);
    Some((start, start + utf16_len(name)))
}
