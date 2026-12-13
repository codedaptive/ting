//! `blank_control`: the fork's `blankControl` in `src/extraction/razor-script.ts`.

use super::{
    blanking::blank_span, keep_emitted_script::keep_emitted_script, past_bracket::past_bracket,
};
use ::source_files::js::js_regex;
use regex::bytes::Regex;
use std::sync::LazyLock;

static CONTINUATION: LazyLock<Option<Regex>> =
    LazyLock::new(|| js_regex(r"^\s*(?:else\s+if\b|else\b|catch\b|finally\b)", ""));

/// Blank a control statement at `at`, retaining recognized emissions; return its end or `limit`.
pub(crate) fn blank_control(s: &[u8], out: &mut [u16], mut at: usize, limit: usize) -> usize {
    let mut i = at;
    loop {
        while i < limit && s[i] != b'{' {
            if s[i] == b'(' {
                let Some(end) = past_bracket(s, i) else {
                    i = limit;
                    break;
                };
                i = end;
            } else {
                i += 1;
            }
        }
        if i >= limit {
            blank_span(out, at, limit);
            return limit;
        }
        let Some(end) = past_bracket(s, i).filter(|&end| end <= limit) else {
            blank_span(out, at, limit);
            return limit;
        };
        blank_span(out, at, i + 1);
        keep_emitted_script(s, out, i + 1, end - 1);
        blank_span(out, end - 1, end);
        // Match the fork's 32-unit window so continuation recognition has the same limit.
        if !CONTINUATION
            .as_ref()
            .is_some_and(|re| re.is_match(&s[end..s.len().min(end + 32)]))
        {
            return end;
        }
        at = end;
        i = end;
    }
}
