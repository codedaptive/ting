//! `blank_cpp_pointer_annotation_macros`: the fork's `blankCppPointerAnnotationMacros`.

use extract_preparse_common::mask::{blank_spans, mask_cpp_code, push_run_tokens};
use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_files::js::is_js_space;
use ::source_files::js::is_word;
use ::source_files::js::js_regex;
use ::source_files::js::js_view;
use ::source_files::js::word_end;

/// Operator keywords a name after the run may not be (`a * FOO_X and b`).
const ALT_OPERATORS: &[&[u8]] =
    &[b"and", b"and_eq", b"bitand", b"bitor", b"compl", b"not", b"not_eq", b"or", b"or_eq", b"xor", b"xor_eq"];

/// Blank attribute macros between a pointer or reference and the name it declares: protobuf's nullability
/// annotations (`const Descriptor* PROTOBUF_NONNULL descriptor()`, `Any* PROTOBUF_RESTRICT PROTOBUF_NONNULL
/// other`). The macro is ALL-CAPS with an underscore, right after `*` or `&`, and followed by a name, `::` or
/// another `*`; a product (`sizeof(int) * CHAR_BIT * 3`, `n * MAX_LEN + 1`) or a bit test is left alone. Matched on
/// `mask_cpp_code`; C++ only.
pub(crate) fn blank_cpp_pointer_annotation_macros(units: &[u16]) -> Vec<u16> {
    // The fork's quick test, on the source as written.
    static QUICK: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"[*&]\s*[A-Z][A-Z0-9]*_", ""));
    if !QUICK.as_ref().is_some_and(|re| re.is_match(&js_view(units))) {
        return units.to_vec();
    }
    let code = mask_cpp_code(units);
    let mut spans = Vec::new();
    let mut at = 0;
    while at < code.len() {
        if !matches!(code[at], b'*' | b'&') {
            at += 1;
            continue;
        }
        let Some((run_start, run_end)) = annotation_run(&code, at) else {
            at += 1;
            continue;
        };
        let next_at = run_end;
        if code[at] == b'&' && code.get(run_end) == Some(&b'*') {
            at = next_at;
            continue;
        }
        if multiplies(&code[at.saturating_sub(40)..at]) {
            at = next_at;
            continue;
        }
        push_run_tokens(&mut spans, &code, run_start, run_end);
        at = next_at;
    }
    blank_spans(units, &spans)
}

/// `[*&]\s*((?:MACRO(?:\s+|(?=\*)))+)(?=\*|::|(?!ALT_OPERATOR\b)[A-Za-z_~])` at `at`: the run's span.
fn annotation_run(code: &[u8], at: usize) -> Option<(usize, usize)> {
    let start = at + 1 + code[at + 1..].iter().take_while(|&&b| is_js_space(b)).count();
    let mut ends = Vec::new();
    let mut i = start;
    loop {
        let word = word_end(code, i);
        let token = &code[i..word];
        let is_macro = token.first().is_some_and(u8::is_ascii_uppercase)
            && token[1..].contains(&b'_')
            && token.iter().all(|&b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');
        if !is_macro {
            break;
        }
        let after = word + code[word..].iter().take_while(|&&b| is_js_space(b)).count();
        if after == word && code.get(word) != Some(&b'*') {
            break;
        }
        ends.push(after);
        i = after;
    }
    ends.into_iter().rev().find(|&end| follows(code, end)).map(|end| (start, end))
}

fn follows(code: &[u8], end: usize) -> bool {
    match code.get(end) {
        Some(b'*') => true,
        Some(b':') => code.get(end + 1) == Some(&b':'),
        Some(&b) if b.is_ascii_alphabetic() || b == b'_' || b == b'~' => {
            !ALT_OPERATORS.contains(&&code[end..word_end(code, end)])
        }
        _ => false,
    }
}

/// `/(?:[)\]]|\b\d[\w.]*)\s*$/` on the 40 units before the `*`: a closing bracket or a number ends there.
fn multiplies(before: &[u8]) -> bool {
    let text = &before[..before.len() - before.iter().rev().take_while(|&&b| is_js_space(b)).count()];
    if matches!(text.last(), Some(b')' | b']')) {
        return true;
    }
    let run = text.iter().rev().take_while(|&&b| is_word(b) || b == b'.').count();
    let start = text.len() - run;
    (start..text.len()).any(|p| text[p].is_ascii_digit() && (p == 0 || !is_word(text[p - 1])))
}
