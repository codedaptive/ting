//! `blank_c_trailing_param_attr_macros`: the fork's `blankCTrailingParamAttrMacros`.

use ::source_files::js::is_word;
use ::source_files::js::js_view;
use ::source_files::js::word_end;

/// Blank an ALL-CAPS attribute macro of at least three units after a parameter's name, right before `,` or `)`:
/// git's `int argc UNUSED,` and `struct repository *repo UNUSED)`, `MAYBE_UNUSED`, `G_GNUC_UNUSED`. Two identifiers
/// in a row there have no other C reading. C only.
pub(crate) fn blank_c_trailing_param_attr_macros(units: &[u16]) -> Vec<u16> {
    let view = js_view(units);
    let mut out = units.to_vec();
    let blanks = |i: usize| view[i..].iter().take_while(|&&b| b == b' ' || b == b'\t').count();
    let mut at = 0;
    while at < view.len() {
        let name_start = view[at].is_ascii_alphabetic() || view[at] == b'_';
        if !name_start || (at > 0 && is_word(view[at - 1])) {
            at += 1;
            continue;
        }
        let name_end = word_end(&view, at);
        let macro_start = name_end + blanks(name_end);
        let macro_end = word_end(&view, macro_start);
        let m = &view[macro_start..macro_end];
        let caps = m.len() >= 3
            && m[0].is_ascii_uppercase()
            && m.iter().all(|&b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');
        let closes = matches!(view.get(macro_end + blanks(macro_end)), Some(b',' | b')'));
        if macro_start > name_end && caps && closes {
            out[macro_start..macro_end].fill(u16::from(b' '));
            at = macro_end;
        } else {
            at += 1;
        }
    }
    out
}
