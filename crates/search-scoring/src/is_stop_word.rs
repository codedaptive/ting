//! `is_stop_word`: the fork's `STOP_WORDS` (query-utils.ts:60-78).

use std::collections::HashSet;
use std::sync::OnceLock;

/// Generic English and code-noise words. Common symbol names (`get`, `set`, `add`, `build`, `find`, `list`) are
/// deliberately not here.
const STOP_WORDS: &str = "\
    the a an and or but in on at to for of with by from is it that this are was be has had have do does did will \
    would could should may might can shall not no all each every how what where when who which why i me my we our \
    you your he she they show give tell been done made used using work works found also into then than just more \
    some such over only out its so up as if look need needs want happen happens affect affected break breaks \
    failing implemented implement \
    code file files function method class type fix bug called";

/// Whether `word` (compared as given: callers pass lowercase) is a search stop word.
pub fn is_stop_word(word: &str) -> bool {
    static SET: OnceLock<HashSet<&'static str>> = OnceLock::new();
    SET.get_or_init(|| STOP_WORDS.split_whitespace().collect())
        .contains(word)
}
