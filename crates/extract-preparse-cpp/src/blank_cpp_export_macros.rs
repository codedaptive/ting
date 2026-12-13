//! `blank_cpp_export_macros`: the fork's `blankCppExportMacros`.

use extract_preparse_common::mask::{blank_spans, mask_cpp_code, push_run_tokens};
use super::skip_cpp_angle_args;
use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_files::js::is_js_space;
use ::source_files::js::is_word;
use ::source_files::js::js_regex;
use ::source_files::js::js_view;
use ::source_files::js::paren_group_end;
use ::source_files::js::word_end;

/// Blank the export and attribute macros between `class`/`struct` and the class's name when a base clause or a body
/// follows (`class MYLIB_API Meter : public Base`, `class PROTOBUF_EXPORT PROTOBUF_FUTURE_X Any final :`,
/// `struct ALIGN_AS(64U) HandleImpl {`): tree-sitter takes the macro for the name. The whole run of ALL-CAPS
/// macros (with arguments) is blanked; the last name before the guard is the class, template arguments and `final`
/// allowed after it. Matched on `mask_cpp_code`; C++ only.
pub(crate) fn blank_cpp_export_macros(units: &[u16]) -> Vec<u16> {
    // The fork's quick test, on the source as written.
    static QUICK: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"\b(?:class|struct)\s+[A-Z][A-Z0-9_]", ""));
    if !QUICK.as_ref().is_some_and(|re| re.is_match(&js_view(units))) {
        return units.to_vec();
    }
    let code = mask_cpp_code(units);
    let mut spans = Vec::new();
    let mut at = 0;
    while at < code.len() {
        let key = if code[at..].starts_with(b"class") { 5 } else if code[at..].starts_with(b"struct") { 6 } else { 0 };
        if key == 0 || (at > 0 && is_word(code[at - 1])) {
            at += 1;
            continue;
        }
        let Some((run_start, run_end, end)) = class_head(&code, at + key) else {
            at += 1;
            continue;
        };
        at = end;
        let mut i = skip(&code, end);
        if code.get(i) == Some(&b'<') {
            let Some(after) = skip_cpp_angle_args(&code, i) else { continue };
            i = skip(&code, after);
        }
        if code[i..].starts_with(b"final") && code.get(i + 5).is_none_or(|&b| !is_word(b)) {
            i = skip(&code, i + 5);
        }
        let opens = code.get(i) == Some(&b'{') || (code.get(i) == Some(&b':') && code.get(i + 1) != Some(&b':'));
        if opens {
            push_run_tokens(&mut spans, &code, run_start, run_end);
        }
    }
    blank_spans(units, &spans)
}

fn skip(code: &[u8], mut i: usize) -> usize {
    while i < code.len() && is_js_space(code[i]) {
        i += 1;
    }
    i
}

/// `\s+((?:[A-Z][A-Z0-9_]+(?:\s*\(…\))?\s+)+)(?!final\b)[A-Za-z_]\w*(?:\s*::\s*[A-Za-z_]\w*)*` after the class
/// key: the run's span and the end of the name, the run as long as a name still follows it.
fn class_head(code: &[u8], from: usize) -> Option<(usize, usize, usize)> {
    let run_start = skip(code, from);
    if run_start == from {
        return None;
    }
    let mut ends = Vec::new();
    let mut i = run_start;
    loop {
        let word = word_end(code, i);
        let caps = word - i >= 2
            && code[i].is_ascii_uppercase()
            && code[i..word].iter().all(|&b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');
        if !caps {
            break;
        }
        let token_end = paren_group_end(code, skip(code, word), 2).unwrap_or(word);
        let next = skip(code, token_end);
        if next == token_end {
            break;
        }
        ends.push(next);
        i = next;
    }
    ends.iter().rev().find_map(|&run_end| {
        let name_end = word_end(code, run_end);
        let is_final = &code[run_end..name_end] == b"final";
        if is_final || !code.get(run_end).is_some_and(|&b| b.is_ascii_alphabetic() || b == b'_') {
            return None;
        }
        let mut end = name_end;
        loop {
            let colons = skip(code, end);
            if !code[colons..].starts_with(b"::") {
                break;
            }
            let name = skip(code, colons + 2);
            if !code.get(name).is_some_and(|&b| b.is_ascii_alphabetic() || b == b'_') {
                break;
            }
            end = word_end(code, name);
        }
        Some((run_start, run_end, end))
    })
}
