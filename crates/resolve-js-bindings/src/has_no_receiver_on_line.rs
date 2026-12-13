//! `has_no_receiver_on_line`: whether a bare reference has no receiver where it is written.

use resolve_syntax::is_js_space;
use resolve_name_memo::ExactNameMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::source_text::is_js_word_char;
use ::resolve_base::source_text::rust_byte_column;
use ::resolve_base::types::UnresolvedRef;
use std::sync::PoisonError;

/// The fork's `(?<![\w$])name\s*\(` on a lower-cased line: where `name` is first written as a call, not inside a
/// longer name.
fn called_at(line: &str, name: &str) -> Option<usize> {
    (0..line.len()).filter(|&at| line.is_char_boundary(at)).find(|&at| {
        let before = line[..at].chars().next_back();
        !before.is_some_and(is_js_word_char)
            && line[at..].strip_prefix(name).is_some_and(|rest| rest.trim_start_matches(is_js_space).starts_with('('))
    })
}

/// JS `lower.startsWith(name, at)` at the UTF-16 index `at`: for a non-empty name, false past the end of `lower`, and
/// inside a surrogate pair, where `rust_byte_column` clamps to the start of that character; an empty name matches
/// anywhere.
fn written_at(lower: &str, name: &str, at: u32) -> bool {
    let byte = rust_byte_column(lower, at);
    name.is_empty()
        || (lower[..byte].encode_utf16().count() == at as usize && lower[byte..].starts_with(name))
}

/// The fork's `/\.\s*$/.test(line.slice(0, start))`: whether the first `start` UTF-16 units of `line` end in a `.`
/// followed only by JS `\s` whitespace. A cut inside a surrogate pair leaves a lone high surrogate last, which is
/// neither, so the answer is false there; anywhere else `rust_byte_column` is an exact character boundary.
fn dot_before(line: &str, start: u32) -> bool {
    let cuts_a_pair = start
        .checked_sub(1)
        .and_then(|last| line.encode_utf16().nth(usize::try_from(last).ok()?))
        .is_some_and(|unit| (0xD800..=0xDBFF).contains(&unit));
    !cuts_a_pair && line[..rust_byte_column(line, start)].trim_end_matches(is_js_space).ends_with('.')
}

/// Fork `readNoReceiverOnLine` (`name-matcher.ts:8839-8851`), on the file read through `memo`. Line and name are
/// lower-cased as JS `toLowerCase` does (Unicode). Positions are UTF-16 indexes, as in the fork: one found in the
/// lower-cased line is used on the original line unchanged, so where lower-casing changes a character's length
/// (`İ` becomes `i` and U+0307) the line is cut where the fork cuts it. The line is cut on UTF-16 units, so a cut
/// inside a surrogate pair keeps the lone high surrogate and finds no receiver; whitespace is JS's `\s`.
fn read_no_receiver_on_line(r: &UnresolvedRef, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> bool {
    let file = memo.file(ctx, &r.file_path);
    let Some(line) = r.line.checked_sub(1).and_then(|i| file.as_deref()?.lines.get(usize::try_from(i).ok()?)) else {
        return true;
    };
    let lower = line.to_lowercase();
    let name = r.reference_name.to_lowercase();
    let before = u32::try_from(name.encode_utf16().count()).ok().and_then(|len| r.column.checked_sub(len));
    let start = if written_at(&lower, &name, r.column) {
        Some(r.column)
    } else if let Some(before) = before.filter(|&at| written_at(&lower, &name, at)) {
        Some(before)
    } else {
        called_at(&lower, &name).and_then(|byte| u32::try_from(lower[..byte].encode_utf16().count()).ok())
    };
    // Not on its line at all: a link of a chain written across lines.
    start.is_some_and(|start| !dot_before(line, start))
}

/// Fork `hasNoReceiverOnLine` (`name-matcher.ts:8828-8837`): whether `r` is receiver-less where it is written, name
/// case aside: the name is not preceded by a `.` on its line (true when the line cannot be read; false when the name
/// is not on it). Shared by C#'s scope filter (`is_csharp_member_in_scope`) and CFML's (`is_cfml_method_in_scope`);
/// kept in `memo.no_receiver_lines` per reference site, as the scope filters ask it once per candidate. The lock is not
/// held while the line is read, since reading a file takes `memo`'s file lock.
pub fn has_no_receiver_on_line(r: &UnresolvedRef, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> bool {
    let site = (r.file_path.clone(), r.line, r.column, r.reference_name.clone());
    if let Some(&known) = memo.no_receiver_lines.lock().unwrap_or_else(PoisonError::into_inner).get(&site) {
        return known;
    }
    let answer = read_no_receiver_on_line(r, ctx, memo);
    memo.no_receiver_lines.lock().unwrap_or_else(PoisonError::into_inner).insert(site, answer);
    answer
}
