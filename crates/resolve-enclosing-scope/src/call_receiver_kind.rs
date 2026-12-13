//! `call_receiver_kind`: how a call recorded by its bare name names its receiver (fork `callReceiverKind`,
//! `name-matcher.ts:14210-14235`).

use resolve_written_receiver::is_browser_host_global;
use crate::receiver_kind::ReceiverKind;
use crate::word_positions::word_positions;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use resolve_base_text::rust_byte_column;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;

/// `super.`, `super(…).` or `super<…>.` ending the text before the name, after a character that cannot continue it.
const SUPER: &str = r"(?:^|[^0-9A-Za-z_$.])super(?:\s*\([^()]*\)|<[^<>]*>)?\s*\.\s*$";
/// `this.` or `this?.` ending it.
const THIS: &str = r"(?:^|[^0-9A-Za-z_$.])this\s*\??\.\s*$";
/// `self.` or `self?.` ending it.
const SELF: &str = r"(?:^|[^0-9A-Za-z_$.])self\s*\??\.\s*$";
/// Python's `cls.` ending it.
const CLS: &str = r"(?:^|[^0-9A-Za-z_$.])cls\s*\.\s*$";
/// Any other member access ending it.
const MEMBER_ACCESS: &str = r"(?:\.|->|::)\s*$";

/// How `r` names its receiver, read back from its line: the extractor records `render()`, `this.render()`,
/// `self.render()` and `super.render()` all as `render`. The name is taken at its first whole-word place at or after
/// the reference's column (read as UTF-16 units, through `rust_byte_column`), else its last one before (Dart's column
/// is the argument list). Only the languages' own words count: a JS `self` the file uses only as the browser's global
/// object (`is_browser_host_global`) is no instance, and `cls.` is one only in Python. `None` when the line cannot be
/// read, does not write the name, or the call is on any other receiver.
pub(crate) fn call_receiver_kind(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ReceiverKind> {
    let lines = file_lines(ctx, &r.file_path)?;
    let line = lines.get(usize::try_from(r.line).ok()?.checked_sub(1)?)?;
    let column = rust_byte_column(line, r.column);
    let mut at = None;
    for found in word_positions(line, &r.reference_name) {
        at = Some(found);
        if found >= column {
            break;
        }
    }
    let before = &line[..at?];
    let ends = |pattern: &str| cached_regex(pattern).is_some_and(|re| re.is_match(before));
    if ends(SUPER) {
        return Some(ReceiverKind::Super);
    }
    if ends(THIS) {
        return Some(ReceiverKind::This);
    }
    if ends(SELF) {
        return (!is_browser_host_global("self", r, ctx)).then_some(ReceiverKind::This);
    }
    if r.language == Language::Python && ends(CLS) {
        return Some(ReceiverKind::This);
    }
    (!ends(MEMBER_ACCESS)).then_some(ReceiverKind::Bare)
}
