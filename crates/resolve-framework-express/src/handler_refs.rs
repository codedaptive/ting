//! What a route call's handler contributes: a reference to a named handler, or the calls and replies of an inline
//! one (fork 4fdda779 src/resolution/frameworks/express.ts:504-604).

use crate::handler_arg::handler_arg;
use crate::handler_call_names::handler_call_names;
use crate::reply_refs::reply_refs;
use crate::function_body_end::function_body_end;
use crate::match_delim::match_delim;
use resolve_framework_syntax::extract_tail_ident;
use resolve_framework_syntax::source_site;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::{EdgeKind, Node};
use regex::Regex;
use std::sync::LazyLock;

// express.ts:549: a `function` that opens the argument, directly or inside wrapper calls (`asyncHandler(function`).
// `\w` and `\b` are ASCII, as in JavaScript.
static OPENING: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:[A-Za-z_$][A-Za-z0-9_$.]*\s*\(\s*)*(?:async\s+)?function(?-u:\b)[^(]*\(").ok()
});

/// The references from `route` to its handler, read from `args` (the call's argument text with strings and regex
/// bodies blanked, starting at byte `args_start` of `safe`). A named handler gives one `References` reference to
/// its last identifier (`ctrl.list` -> `list`). An inline function (an arrow, a `function` expression, or either
/// inside a wrapper call) gives a `Calls` reference per name `handler_call_names` finds in its body, then its
/// `reply_refs`. `safe` is `content` with comments blanked, byte for byte.
pub(crate) fn handler_refs(content: &str, safe: &str, args_start: usize, args: &str, route: &Node) -> Vec<UnresolvedRef> {
    let Some((start, text)) = handler_arg(args) else {
        return Vec::new();
    };
    let Some(from) = body_from(text) else {
        // express.ts:571-576: a named handler.
        let after_comma = &text[text.rfind(',').map_or(0, |comma| comma + 1)..];
        return extract_tail_ident(text)
            .or_else(|| extract_tail_ident(after_comma))
            .map(|name| vec![source_site(route, name, EdgeKind::References)])
            .unwrap_or_default();
    };
    let (offset, len) = body_span(&text[from..]);
    let body_start = args_start + start + from + offset;
    let body = body_start..body_start + len;
    let mut refs: Vec<UnresolvedRef> = handler_call_names(safe.get(body.clone()).unwrap_or_default())
        .into_iter()
        .map(|name| source_site(route, name, EdgeKind::Calls))
        .collect();
    refs.extend(reply_refs(content, safe, body, route));
    refs
}

/// Where the inline handler's body starts in `text`: after its arrow, or after its `function`'s parameter list.
/// `None` for a named handler (express.ts:543-583). Inside a wrapper, a `function` followed by an arrow after its
/// body is a callback and the arrow is the handler; one followed by more arguments is not the handler at all.
fn body_from(text: &str) -> Option<usize> {
    let arrow = text.find("=>").map(|at| at + 2);
    let Some(opening) = OPENING.as_ref().and_then(|re| re.find(text)) else {
        return arrow;
    };
    let fn_at = opening.as_str().rfind("function")?;
    if let Some(fn_end) = function_body_end(text, fn_at).filter(|_| opening.as_str()[..fn_at].contains('(')) {
        if let Some(later) = text[fn_end..].find("=>") {
            return Some(fn_end + later + 2);
        }
        if !text[fn_end + 1..].chars().all(|c| c.is_whitespace() || c == ')') {
            return None;
        }
    }
    let params_open = fn_at + text[fn_at..].find('(')?;
    Some(match_delim(text, params_open, b'(', b')').map_or(text.len(), |close| close + 1))
}

/// The body within `after` (the text after the arrow or parameter list), as (offset, length): inside its balanced
/// braces when `after` opens with `{`, else all of `after`, an arrow's expression (express.ts:584-594).
fn body_span(after: &str) -> (usize, usize) {
    match after.find('{') {
        Some(brace) if after[..brace].trim().is_empty() => match_delim(after, brace, b'{', b'}')
            .map_or((0, after.len()), |close| (brace + 1, close - brace - 1)),
        _ => (0, after.len()),
    }
}
