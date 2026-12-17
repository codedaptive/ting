//! `function_parts`: an arrow function's or a `function`'s parameters and body (4fdda779
//! frameworks/react.ts:1645-1694, with `arrowAt`).

use std::sync::LazyLock;

use regex::Regex;

use crate::function_parts_type::FunctionParts;
use crate::identifier_len::identifier_len;
use crate::js_regex::js_regex;
use shared_text::trim_js_whitespace as js_trim;
use resolve_framework_object_literal::match_bracket;
use resolve_framework_object_literal::skip_string;
use shared_text::is_js_whitespace as is_js_space;

static ASYNC: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| js_regex(r"^async\b\s*"));
static FUNCTION: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| js_regex(r"^function\b\s*\*?\s*(?:[A-Za-z_$][\w$]*\s*)?"));

/// The parts of `text` when it is a function, its `async` and return type skipped; `None` for any other expression.
pub fn function_parts(text: &str) -> Option<FunctionParts<'_>> {
    let mut s = js_trim(text);
    if let Some(m) = ASYNC.as_ref().ok()?.find(s) {
        s = &s[m.end()..];
    }
    let keyword = FUNCTION.as_ref().ok()?.find(s).map(|m| m.end());
    if let Some(end) = keyword {
        s = &s[end..];
    }
    let (params, mut rest) = if s.starts_with('(') {
        let close = match_bracket(s, 0)?;
        (&s[1..close], s[close + 1..].trim_start_matches(is_js_space))
    } else {
        let len = if keyword.is_some() {
            0
        } else {
            identifier_len(s)
        };
        if len == 0 {
            return None;
        }
        (&s[..len], s[len..].trim_start_matches(is_js_space))
    };
    // `async (): Promise<RouteProps> => …`
    if keyword.is_none() && rest.starts_with(':') {
        rest = &rest[arrow_at(rest)?..];
    }
    if keyword.is_some() {
        return block_inside(rest).map(|body| FunctionParts {
            params,
            body,
            block: true,
        });
    }
    let body = js_trim(rest.strip_prefix("=>")?);
    if !body.starts_with('{') {
        return Some(FunctionParts {
            params,
            body,
            block: false,
        });
    }
    block_inside(body).map(|body| FunctionParts {
        params,
        body,
        block: true,
    })
}

/// The inside of `text` when it is one `{…}` block and nothing more.
fn block_inside(text: &str) -> Option<&str> {
    (text.starts_with('{') && match_bracket(text, 0) == Some(text.len() - 1))
        .then(|| &text[1..text.len() - 1])
}

/// Where the first `=>` outside brackets and strings is in `text` (frameworks/react.ts:1681-1694).
fn arrow_at(text: &str) -> Option<usize> {
    let b = text.as_bytes();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'"' | b'\'' | b'`' => i = skip_string(text, i)?,
            b'{' | b'(' | b'[' => i = match_bracket(text, i)?,
            b'=' if b.get(i + 1) == Some(&b'>') => return Some(i),
            _ => {}
        }
        i += 1;
    }
    None
}
