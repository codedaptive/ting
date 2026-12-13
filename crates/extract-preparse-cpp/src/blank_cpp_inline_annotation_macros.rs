//! `blank_cpp_inline_annotation_macros`: the fork's `blankCppInlineAnnotationMacros`.

use ::source_files::cpp::RawStrings;
use ::source_files::js::blank_units;
use ::source_files::js::is_js_space;
use ::source_files::js::is_word;
use ::source_files::js::js_view;
use ::source_files::js::quoted_paren_close;
use ::source_files::js::word_end;

/// Blank an Unreal annotation macro written mid-line inside a declaration, with its arguments: an enum value's
/// `UMETA(DisplayName="…")`, a parameter's `UPARAM(ref)`, a `UE_DEPRECATED…(…)` wedged into a `using` or member
/// declaration. The names are Unreal's own, so no other code is touched; literals are skipped while balancing the
/// parentheses, and raw strings are masked. Line endings stay. C++ only.
pub(crate) fn blank_cpp_inline_annotation_macros(units: &[u16]) -> Vec<u16> {
    let raw = RawStrings::mask(units);
    let source = js_view(&raw.masked);
    let mut chars = raw.masked.clone();
    let mut changed = false;
    let mut at = 0;
    while at < source.len() {
        if !is_word(source[at]) || (at > 0 && is_word(source[at - 1])) {
            at += 1;
            continue;
        }
        let end = word_end(&source, at);
        let word = &source[at..end];
        if !(word == b"UMETA" || word == b"UPARAM" || word.starts_with(b"UE_DEPRECATED")) {
            at = end;
            continue;
        }
        let open = end + source[end..].iter().take_while(|&&b| is_js_space(b)).count();
        if source.get(open) != Some(&b'(') {
            at = end;
            continue;
        }
        match quoted_paren_close(&source, open) {
            Some(close) => {
                blank_units(&mut chars, at, close + 1, b"\r\n");
                changed = true;
                at = close + 1;
            }
            None => at = open + 1,
        }
    }
    if !changed {
        return units.to_vec();
    }
    raw.restore(chars)
}
