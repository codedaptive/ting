//! `blank_cpp_leading_attribute_macros`: the fork's `blankCppLeadingAttributeMacros`.

use std::sync::LazyLock;

use regex::bytes::Regex;

use extract_preparse_common::mask::{blank_spans, mask_cpp_code, push_run_tokens};
use super::leading_declaration_follows;
use ::source_files::js::is_js_space;
use ::source_files::js::is_line_start;
use ::source_files::js::js_regex;
use ::source_files::js::js_view;
use ::source_files::js::word_end;

/// Blank attribute macros that open a declaration, at the start of a line or after a `[[…]]` attribute:
/// protobuf's `PROTOBUF_FUTURE_ADD_EARLY_NODISCARD absl::string_view name() const {`, `[[nodiscard]]
/// PROTOBUF_NDEBUG_INLINE Ptr<T> Make(…)`, googletest's `GTEST_API_ std::string Join(…)`, {fmt}'s `FMT_EXPORT
/// struct …`. The macros (ALL-CAPS with an underscore; several may stack) must be followed by what cannot follow a
/// type name (`leading_declaration_follows`), so `DWORD_PTR value = 0;` stays. Matched on `mask_cpp_code`; C++
/// only.
pub(crate) fn blank_cpp_leading_attribute_macros(units: &[u16]) -> Vec<u16> {
    // The fork's quick test, on the source as written.
    static QUICK: LazyLock<Option<Regex>> =
        LazyLock::new(|| js_regex(r"(?:^|\]\])[ \t]*[A-Z][A-Z0-9]*_[A-Z0-9_]*\s", "m"));
    if !QUICK.as_ref().is_some_and(|re| re.is_match(&js_view(units))) {
        return units.to_vec();
    }
    let code = mask_cpp_code(units);
    let mut spans = Vec::new();
    let mut at = 0;
    while at < code.len() {
        let starts = [is_line_start(&code, at).then_some(at), code[at..].starts_with(b"]]").then_some(at + 2)];
        let found = starts.into_iter().flatten().find_map(|from| {
            let run_start = from + code[from..].iter().take_while(|&&b| b == b' ' || b == b'\t').count();
            run_end(&code, run_start).map(|end| (run_start, end))
        });
        match found {
            Some((run_start, end)) => {
                push_run_tokens(&mut spans, &code, run_start, end);
                at = end.max(at + 1);
            }
            None => at += 1,
        }
    }
    blank_spans(units, &spans)
}

/// `(?:[A-Z][A-Z0-9]*_[A-Z0-9_]*\s+)+` at `start`, as long as a declaration still follows it: the run's end.
fn run_end(code: &[u8], start: usize) -> Option<usize> {
    let mut ends = Vec::new();
    let mut i = start;
    loop {
        let word = word_end(code, i);
        let w = &code[i..word];
        let is_macro = w.first().is_some_and(u8::is_ascii_uppercase)
            && w[1..].contains(&b'_')
            && w.iter().all(|&b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');
        let after = word + code[word..].iter().take_while(|&&b| is_js_space(b)).count();
        if !is_macro || after == word {
            break;
        }
        ends.push(after);
        i = after;
    }
    ends.into_iter().rev().find(|&end| end < code.len() && leading_declaration_follows(code, end))
}
