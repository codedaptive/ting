//! `past_expression`: the fork's `pastExpression` in `src/extraction/razor-script.ts`.

use super::past_bracket::past_bracket;
use ::source_files::js::js_regex;
use regex::bytes::Regex;
use std::sync::LazyLock;

static AWAIT: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"^await\s+", ""));
static NAME: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"^[A-Za-z_]\w*", ""));
static GENERIC: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"^<[A-Z][\w.,\s<>?]*>\(", ""));
static MEMBER: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"^\w+", ""));

/// Past names, members, calls and indexers of the implicit expression after an `@`.
pub(crate) fn past_expression(s: &[u8], at: usize) -> usize {
    let mut i = at;
    // These bounded UTF-16 windows are the fork's recognition limits, not whole-tail matches.
    if let Some(awaited) = AWAIT
        .as_ref()
        .and_then(|re| re.find(&s[i..s.len().min(i + 16)]))
    {
        i += awaited.len();
    }
    let Some(name) = NAME
        .as_ref()
        .and_then(|re| re.find(&s[i..s.len().min(i + 128)]))
    else {
        return at;
    };
    i += name.len();
    loop {
        match s.get(i) {
            Some(b'(' | b'[') => {
                let Some(end) = past_bracket(s, i) else {
                    return i;
                };
                i = end;
            }
            Some(b'<')
                if GENERIC
                    .as_ref()
                    .is_some_and(|re| re.is_match(&s[i..s.len().min(i + 80)])) =>
            {
                // The generic-call match includes `(`, so its position exists.
                if let Some(open) = s[i..].iter().position(|&c| c == b'(') {
                    i += open;
                }
            }
            Some(b'.') if name_start(s.get(i + 1)) => {
                i += 1;
                i += member_length(s, i);
            }
            Some(b'?') if s.get(i + 1) == Some(&b'.') && name_start(s.get(i + 2)) => {
                i += 2;
                i += member_length(s, i);
            }
            _ => return i,
        }
    }
}

fn name_start(c: Option<&u8>) -> bool {
    c.is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_')
}

fn member_length(s: &[u8], at: usize) -> usize {
    MEMBER
        .as_ref()
        .and_then(|re| re.find(&s[at..s.len().min(at + 128)]))
        .map_or(0, |m| m.len())
}
