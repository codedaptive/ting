//! `push_run_tokens`: the fork's `pushCppRunTokens`.

use ::source_files::js::is_js_space;
use ::source_files::js::paren_group_end;

/// Add a span for each macro of the run `code[start..end]`, with its arguments, leaving what lies between them: the
/// matches of the fork's `CPP_RUN_TOKEN_RE`, `[A-Z][A-Z0-9_]*(?:\s*\(…\))?` with parentheses nested at most three
/// deep, read inside the run only.
pub fn push_run_tokens(spans: &mut Vec<(usize, usize)>, code: &[u8], start: usize, end: usize) {
    let run = &code[..end];
    let mut i = start;
    while i < end {
        if !run[i].is_ascii_uppercase() {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        while j < end && (run[j].is_ascii_uppercase() || run[j].is_ascii_digit() || run[j] == b'_') {
            j += 1;
        }
        let mut k = j;
        while k < end && is_js_space(run[k]) {
            k += 1;
        }
        let token_end = paren_group_end(run, k, 3).unwrap_or(j);
        spans.push((i, token_end));
        i = token_end;
    }
}
