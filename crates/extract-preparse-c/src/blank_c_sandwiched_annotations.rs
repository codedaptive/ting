//! `blank_c_sandwiched_annotations`: the fork's `blankCSandwichedAnnotations`.

use ::source_files::js::is_word;
use ::source_files::js::js_view;
use ::source_files::js::word_end;

const ANNOTATIONS: [&[u8]; 5] = [b"noinline_for_stack", b"nokprobe_inline", b"noinline", b"notrace", b"noinstr"];

/// Blank a lowercase compiler annotation sandwiched between a storage class and the rest of a declaration
/// (`static notrace void tick(…)`, `static nokprobe_inline void arm(…)`). The sandwich is the guard: `static`,
/// `extern` or `inline` right before it, and another word after it, so a variable of that name stays. C only.
pub(crate) fn blank_c_sandwiched_annotations(units: &[u16]) -> Vec<u16> {
    let view = js_view(units);
    let mut out = units.to_vec();
    let blanks = |i: usize| view[i..].iter().take_while(|&&b| b == b' ' || b == b'\t').count();
    let mut at = 0;
    while at < view.len() {
        if !is_word(view[at]) || (at > 0 && is_word(view[at - 1])) {
            at += 1;
            continue;
        }
        let storage_end = [&b"static"[..], b"extern", b"inline"].iter().find(|s| view[at..].starts_with(s)).map(|s| at + s.len());
        let Some(storage_end) = storage_end.filter(|&e| blanks(e) > 0) else {
            at += 1;
            continue;
        };
        let word = storage_end + blanks(storage_end);
        let end = word_end(&view, word);
        let follows = blanks(end) > 0 && view.get(end + blanks(end)).is_some_and(|&b| b.is_ascii_alphabetic() || b == b'_');
        if ANNOTATIONS.contains(&&view[word..end]) && follows {
            out[word..end].fill(u16::from(b' '));
            at = end;
        } else {
            at += 1;
        }
    }
    out
}
