//! `blank_cpp_trailing_attribute_macros`: the fork's `blankCppTrailingAttributeMacros`.

use extract_preparse_common::mask::{blank_spans, mask_cpp_code, push_run_tokens};
use super::closes_parameter_list;
use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_model::js::is_js_space;
use ::source_model::js::is_word;
use ::source_model::js::js_regex;
use ::source_model::js::js_view;
use ::source_model::js::paren_group_end;
use ::source_model::js::word_end;

/// Qualifiers that may stand between a parameter list and a trailing attribute.
const QUALIFIERS: [&[u8]; 7] = [b"const", b"volatile", b"noexcept", b"override", b"final", b"&&", b"&"];

/// Blank attribute macros after a function's parameter list: protobuf's `unknown_fields() const
/// ABSL_ATTRIBUTE_LIFETIME_BOUND {`, `~Any() PROTOBUF_FINAL;`, the thread-safety annotations `void Wait()
/// LOCKS_EXCLUDED(mu_) {`. The `)` must close a parameter list (`closes_parameter_list`); only qualifiers and no
/// blank line may stand between it and the macros (ALL-CAPS, arguments allowed, several may stack); and what
/// follows them may end a declarator (`{`, `;`, `=`, a constructor's `:`, `->`, `override`, `final`, `const`,
/// `noexcept`). Matched on `mask_cpp_code`; C++ only.
pub(crate) fn blank_cpp_trailing_attribute_macros(units: &[u16]) -> Vec<u16> {
    // The fork's quick test, on the source as written.
    static QUICK: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"\)[\s\w&]*?\b[A-Z][A-Z0-9_]{2,}\b", ""));
    if !QUICK.as_ref().is_some_and(|re| re.is_match(&js_view(units))) {
        return units.to_vec();
    }
    let code = mask_cpp_code(units);
    let mut spans = Vec::new();
    let mut at = 0;
    while at < code.len() {
        if code[at] != b')' {
            at += 1;
            continue;
        }
        let Some(macro_start) = candidate(&code, at) else {
            at += 1;
            continue;
        };
        let next = macro_start;
        let between = &code[at..macro_start];
        let blank_line = (0..between.len()).any(|k| {
            between[k] == b'\n' && {
                let rest = &between[k + 1..];
                let pad = rest.iter().take_while(|&&b| b == b' ' || b == b'\t').count();
                rest[pad..].starts_with(b"\n") || rest[pad..].starts_with(b"\r\n")
            }
        });
        if blank_line {
            at = next.max(at + 1);
            continue;
        }
        let run_end = run(&code, macro_start);
        if run_end == macro_start || !follow(&code, run_end) || !closes_parameter_list(&code, at) {
            at = next.max(at + 1);
            continue;
        }
        push_run_tokens(&mut spans, &code, macro_start, run_end);
        at = run_end;
    }
    blank_spans(units, &spans)
}

fn skip(code: &[u8], mut i: usize) -> usize {
    while i < code.len() && is_js_space(code[i]) {
        i += 1;
    }
    i
}

/// An ALL-CAPS word of at least three units at `i` (`[A-Z][A-Z0-9_]{2,}\b`): its end.
fn caps_word(code: &[u8], i: usize) -> Option<usize> {
    let end = word_end(code, i);
    let w = &code[i..end];
    (w.len() >= 3 && w[0].is_ascii_uppercase() && w.iter().all(|&b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_'))
        .then_some(end)
}

/// `\)((?:\s*(?:const|…|&&|&)(?![\w]))*)\s*(?=[A-Z][A-Z0-9_]{2,}\b)` at the `)`: where the macro starts.
fn candidate(code: &[u8], close: usize) -> Option<usize> {
    let mut i = close + 1;
    'reps: loop {
        let k = skip(code, i);
        for q in QUALIFIERS {
            if code[k..].starts_with(q) && code.get(k + q.len()).is_none_or(|&b| !is_word(b)) {
                i = k + q.len();
                continue 'reps;
            }
        }
        break;
    }
    let start = skip(code, i);
    caps_word(code, start).map(|_| start)
}

/// `(?:[A-Z][A-Z0-9_]{2,}\b(?:\s*\(…\))?\s*)+` at `i`, sticky: the run's end.
fn run(code: &[u8], mut i: usize) -> usize {
    while let Some(end) = caps_word(code, i) {
        let after = paren_group_end(code, skip(code, end), 3).unwrap_or(end);
        i = skip(code, after);
    }
    i
}

/// `(?:\{|;|=(?!=)|:(?!:)|->|(?:override|final|const|noexcept)\b)` at `i`, sticky.
fn follow(code: &[u8], i: usize) -> bool {
    match code.get(i) {
        Some(b'{' | b';') => true,
        Some(b'=') => code.get(i + 1) != Some(&b'='),
        Some(b':') => code.get(i + 1) != Some(&b':'),
        Some(b'-') => code.get(i + 1) == Some(&b'>'),
        _ => [&b"override"[..], b"final", b"const", b"noexcept"].contains(&&code[i..word_end(code, i)]),
    }
}
