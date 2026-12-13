//! `dart_prefixed_call_site`: where the prefix of a Dart call written `prefix.name(…)` starts.

use resolve_dart_lexer::is_word_char;
use crate::dart_code_of::dart_code_of;
use resolve_dart_chain_text::dart_name_start;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

/// Where `prefix` starts in the blanked code of a call written `prefix.name(…)` (fork `dartPrefixedCallSite`,
/// `name-matcher.ts:5288-5308`): back from `name` over whitespace a single `.` (not `..` or `?.`), over whitespace
/// the word `prefix`, and before it, over whitespace, no `.`. None when it is written otherwise or the code or the
/// name's start is not found.
pub fn dart_prefixed_call_site(
    r: &UnresolvedRef,
    prefix: &str,
    name: &str,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Option<usize> {
    let code = dart_code_of(&r.file_path, ctx, memo)?;
    let start = dart_name_start(&UnresolvedRef { reference_name: name.to_owned(), ..r.clone() }, &code)?;
    let text = code.text.as_bytes();
    let dot = skip_space_back(text, start)?.checked_sub(1)?;
    if text[dot] != b'.' || dot.checked_sub(1).is_some_and(|k| matches!(text[k], b'.' | b'?')) {
        return None;
    }
    let end = skip_space_back(text, dot).unwrap_or(0);
    let begin = end - text[..end].iter().rev().take_while(|&&c| is_word_char(c)).count();
    if &text[begin..end] != prefix.as_bytes() {
        return None;
    }
    let before = skip_space_back(text, begin).unwrap_or(0);
    (before == 0 || text[before - 1] != b'.').then_some(begin)
}

/// The offset just past the last non-whitespace byte before `at`, or None when only whitespace precedes it.
fn skip_space_back(text: &[u8], at: usize) -> Option<usize> {
    let k = text[..at].iter().rposition(|c| !c.is_ascii_whitespace())?;
    Some(k + 1)
}
