//! `blank_c_auto_inference`: the fork's `blankCAutoInference`.

use ::source_files::js::is_word;
use ::source_files::js::js_view;
use ::source_files::js::word_end;

/// Blank a C23 `auto` type inference, `auto hb = hbr.hb;` (tree-sitter-c predates it): `auto`, blanks, a name,
/// blanks, `=`. The old storage-class `auto int x = 1;` has a type before the `=` and stays. C only.
pub(crate) fn blank_c_auto_inference(units: &[u16]) -> Vec<u16> {
    let view = js_view(units);
    let mut out = units.to_vec();
    let blanks = |i: usize| view[i..].iter().take_while(|&&b| b == b' ' || b == b'\t').count();
    let mut at = 0;
    while let Some(k) = view[at..].windows(4).position(|w| w == b"auto") {
        let start = at + k;
        at = start + 1;
        if start > 0 && is_word(view[start - 1]) {
            continue;
        }
        let name = start + 4 + blanks(start + 4);
        if name == start + 4 || !view.get(name).is_some_and(|&b| b.is_ascii_alphabetic() || b == b'_') {
            continue;
        }
        let end = word_end(&view, name);
        if view.get(end + blanks(end)) == Some(&b'=') {
            out[start..start + 4].fill(u16::from(b' '));
            at = start + 4;
        }
    }
    out
}
