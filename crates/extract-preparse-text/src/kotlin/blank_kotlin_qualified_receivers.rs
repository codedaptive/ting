//! `blank_kotlin_qualified_receivers`: the fork's `blankKotlinQualifiedReceivers` (`languages/kotlin.ts`).

use ::source_files::js::index_of;
use ::source_files::js::is_word;
use ::source_files::js::js_view;

/// Blank the qualifier of each function type's receiver to spaces: `DatabaseConfig.` in
/// `configure: (DatabaseConfig.Builder.() -> Unit)?`, leaving the simple type name. The grammar reads a
/// single-segment receiver (`Builder.() -> Unit`) but not a qualified one, and its error recovery then drops the
/// enclosing class. `X.(` is not an expression, so the shape only occurs in a type. Every offset holds.
///
/// The fork's `QUALIFIED_RECEIVER` is `\b(?:SEG\.)+(?=SEG\.\()` with `SEG` a name and optional flat type arguments
/// (`[A-Za-z_]\w*(?:<[^<>()\n]*>)?`). Each `SEG\.` reads one way only, and a `(` ends the chain, so the lookahead
/// holds only before the chain's last segment: a match is a chain of two or more segments followed by `(`, less its
/// last segment.
pub fn blank_kotlin_qualified_receivers(units: &[u16]) -> Vec<u16> {
    let mut out = units.to_vec();
    let view = js_view(units);
    if index_of(&view, b".(", 0).is_none() {
        return out;
    }
    let mut at = 0;
    while at < view.len() {
        match qualifier_end(&view, at) {
            Some(end) => {
                out[at..end].fill(u16::from(b' '));
                at = end;
            }
            None => at += 1,
        }
    }
    out
}

/// The end of the qualifier a match starting at `at` blanks, or None when no match starts there.
fn qualifier_end(view: &[u8], at: usize) -> Option<usize> {
    if at > 0 && is_word(view[at - 1]) {
        return None;
    }
    let mut ends = vec![at];
    while let Some(next) = segment_dot_end(view, ends[ends.len() - 1]) {
        ends.push(next);
    }
    let last = ends[ends.len() - 1];
    (ends.len() >= 3 && view.get(last) == Some(&b'(')).then(|| ends[ends.len() - 2])
}

/// The offset past `SEG\.` at `at`, or None when none starts there.
fn segment_dot_end(view: &[u8], at: usize) -> Option<usize> {
    let first = *view.get(at)?;
    if !(first.is_ascii_alphabetic() || first == b'_') {
        return None;
    }
    let mut i = at + 1;
    while i < view.len() && is_word(view[i]) {
        i += 1;
    }
    if view.get(i) == Some(&b'<') {
        let close = view[i + 1..].iter().position(|b| matches!(b, b'<' | b'>' | b'(' | b')' | b'\n'));
        if let Some(k) = close.filter(|&k| view[i + 1 + k] == b'>') {
            i += k + 2;
        }
    }
    (view.get(i) == Some(&b'.')).then_some(i + 1)
}
