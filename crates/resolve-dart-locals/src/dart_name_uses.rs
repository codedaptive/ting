//! `dart_name_uses`: where a name is written in a Dart file's code.

use std::sync::{Arc, PoisonError};

use resolve_dart_chain_text::DartCode;
use resolve_dart_lexer::is_word_char;
use resolve_name_memo::ExactNameMemo;

/// The byte offsets where `name` is written in `code`, not as a member (`.name`) and not inside a longer identifier
/// (fork `dartNameUses`, `name-matcher.ts:6069-6079`, its `(?<![\w$.])name(?![\w$])`). Kept in `memo` by `file_path`
/// and name until `DartMemo::clear`; the code is read only the first time.
pub fn dart_name_uses(code: &DartCode, file_path: &str, name: &str, memo: &ExactNameMemo) -> Arc<Vec<usize>> {
    let mut chain = memo.dart.chain.lock().unwrap_or_else(PoisonError::into_inner);
    let key = (file_path.to_owned(), name.to_owned());
    chain.name_uses.entry(key).or_insert_with(|| Arc::new(uses_of(&code.text, name))).clone()
}

/// The offsets of `name` in `text` that stand alone, found left to right as a global regex finds them: each search
/// starts past the last match.
fn uses_of(text: &str, name: &str) -> Vec<usize> {
    let bytes = text.as_bytes();
    let mut uses = Vec::new();
    let mut from = 0;
    while let Some(found) = text.get(from..).and_then(|rest| rest.find(name)) {
        let at = from + found;
        let free_before = !at.checked_sub(1).is_some_and(|b| is_word_char(bytes[b]) || bytes[b] == b'.');
        let free_after = !bytes.get(at + name.len()).copied().is_some_and(is_word_char);
        if free_before && free_after {
            uses.push(at);
        }
        let step = text[at..].chars().next().map_or(1, char::len_utf8);
        from = if free_before && free_after && !name.is_empty() { at + name.len() } else { at + step };
    }
    uses
}
