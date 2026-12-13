//! `blank_cpp_declarator_attribute_macros`: the fork's `blankCppDeclaratorAttributeMacros`.

use extract_preparse_common::mask::{blank_spans, mask_cpp_code, push_run_tokens};
use super::follows_declared_name;
use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_files::js::is_js_space;
use ::source_files::js::is_word;
use ::source_files::js::js_regex;
use ::source_files::js::js_view;
use ::source_files::js::paren_group_end;
use ::source_files::js::word_end;

/// Blank attribute macros after the name a declaration declares, or after its array brackets: thread-safety
/// annotations on fields (`port::CondVar cv GUARDED_BY(mu);`), annotated parameters (`const absl::Cord* cord
/// ABSL_ATTRIBUTE_LIFETIME_BOUND)`), section attributes (`offsets[] ABSL_ATTRIBUTE_SECTION_VARIABLE(x) = {`). The
/// macro is ALL-CAPS with an underscore (arguments allowed, several may stack), followed by `;`, `=`, `,` or `)`, and
/// before it stands `]` or a name `follows_declared_name` accepts, so a variable named in capitals stays. Matched on
/// `mask_cpp_code`; C++ only.
pub(crate) fn blank_cpp_declarator_attribute_macros(units: &[u16]) -> Vec<u16> {
    // The fork's quick test, on the source as written (a comment between the name and the macro fails it).
    static QUICK: LazyLock<Option<Regex>> =
        LazyLock::new(|| js_regex(r"[\w\]]\s+[A-Z][A-Z0-9]*_[A-Z0-9_]*\s*[(;=,)]", ""));
    if !QUICK.as_ref().is_some_and(|re| re.is_match(&js_view(units))) {
        return units.to_vec();
    }
    let code = mask_cpp_code(units);
    let mut spans = Vec::new();
    let mut at = 0;
    while at < code.len() {
        let starts_word = is_word(code[at]) && (at == 0 || !(is_word(code[at - 1]) || code[at - 1] == b'$'));
        if !starts_word {
            at += 1;
            continue;
        }
        let end = word_end(&code, at);
        if !annotation_word(&code[at..end]) {
            at = end;
            continue;
        }
        let Some(last) = (0..at).rev().find(|&i| !is_js_space(code[i])) else {
            at = end;
            continue;
        };
        if last == at - 1 || !(is_word(code[last]) || code[last] == b']') {
            at = end;
            continue;
        }
        let run_end = run(&code, at);
        let tail = code.get(run_end).copied();
        let ends = matches!(tail, Some(b';' | b',' | b')')) || (tail == Some(b'=') && code.get(run_end + 1) != Some(&b'='));
        if !ends || (code[last] != b']' && !follows_declared_name(&code, last)) {
            at = end;
            continue;
        }
        push_run_tokens(&mut spans, &code, at, run_end);
        at = run_end;
    }
    blank_spans(units, &spans)
}

/// `[A-Z][A-Z0-9]*_[A-Z0-9_]*` as a whole word.
fn annotation_word(w: &[u8]) -> bool {
    w.first().is_some_and(u8::is_ascii_uppercase)
        && w[1..].contains(&b'_')
        && w.iter().all(|&b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
}

/// `(?:[A-Z][A-Z0-9]*_[A-Z0-9_]*\b(?:\s*\(…\))?\s*)+` at `i`, sticky: the run's end.
fn run(code: &[u8], mut i: usize) -> usize {
    let skip = |mut k: usize| {
        while k < code.len() && is_js_space(code[k]) {
            k += 1;
        }
        k
    };
    loop {
        let end = word_end(code, i);
        if end == i || !annotation_word(&code[i..end]) {
            return i;
        }
        let after = paren_group_end(code, skip(end), 3).unwrap_or(end);
        i = skip(after);
    }
}
