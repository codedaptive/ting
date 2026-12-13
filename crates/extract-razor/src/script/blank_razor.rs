//! `blank_razor`: the fork's `blankRazor` in `src/extraction/razor-script.ts`.

use super::{
    blank_control::blank_control, blanking::blank_span, past_bracket::past_bracket,
    past_expression::past_expression,
};
use ::source_model::js::js_regex;
use regex::bytes::Regex;
use std::sync::LazyLock;

static WORD: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"^[A-Za-z_]\w*", ""));

/// Blank recognized Razor in the scan range; expressions become `0` and controls retain emitted script.
pub(crate) fn blank_razor(s: &[u8], out: &mut [u16], from: usize, to: usize) {
    let mut i = from;
    while i < to {
        let Some(at) = s[i..]
            .iter()
            .position(|&c| c == b'@')
            .map(|at| i + at)
            .filter(|&at| at < to)
        else {
            return;
        };
        // Leave `name@host` and other word-prefixed `@` signs intact, even inside JS strings.
        if at > 0 && (s[at - 1].is_ascii_alphanumeric() || s[at - 1] == b'_') {
            i = at + 1;
            continue;
        }
        match s.get(at + 1) {
            Some(b'@') => {
                blank_span(out, at, at + 1);
                i = at + 2;
            }
            Some(b'*') => {
                let stop = s[at + 2..]
                    .windows(2)
                    .position(|w| w == b"*@")
                    .map_or(to, |end| to.min(at + 2 + end + 2));
                blank_span(out, at, stop);
                i = stop;
            }
            Some(b'{' | b'(') => {
                // Without a closing bracket in range, the construct's end is unknown;
                // stop rather than treat its contents as separate Razor constructs.
                let Some(end) = past_bracket(s, at + 1).filter(|&end| end <= to) else {
                    return;
                };
                blank_span(out, at, end);
                if s[at + 1] == b'(' {
                    // `0` supplies a JavaScript value without changing the span's length.
                    out[at] = u16::from(b'0');
                }
                i = end;
            }
            Some(b':') => {
                blank_span(out, at, at + 2);
                i = at + 2;
            }
            _ => {
                // Match the fork's 32-unit word window so keyword recognition has the same limit.
                let Some(word) = WORD
                    .as_ref()
                    .and_then(|re| re.find(&s[at + 1..s.len().min(at + 33)]))
                else {
                    i = at + 1;
                    continue;
                };
                if matches!(
                    word.as_bytes(),
                    b"if"
                        | b"for"
                        | b"foreach"
                        | b"while"
                        | b"switch"
                        | b"lock"
                        | b"using"
                        | b"try"
                        | b"do"
                ) {
                    i = blank_control(s, out, at, to);
                } else {
                    let end = past_expression(s, at + 1).min(to);
                    blank_span(out, at, end);
                    // Keep a valid value where the server would emit an expression's result.
                    out[at] = u16::from(b'0');
                    i = end.max(at + 1);
                }
            }
        }
    }
}
