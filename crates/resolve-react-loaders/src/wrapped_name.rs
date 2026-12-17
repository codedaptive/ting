//! `wrapped_name`: the component a wrapper call hands over (4fdda779 frameworks/react.ts:638-665).

use std::sync::LazyLock;

use regex::Regex;

use resolve_base_text::is_plain_identifier as is_identifier;
use resolve_react_bindings::js_regex;
use shared_text::trim_js_whitespace as js_trim;
use resolve_framework_object_literal::match_bracket;
use resolve_react_bindings::top_level_items;
use resolve_framework_object_literal::skip_js_space;

// The callee up to its call's `(`. The fork's look-ahead `(?=\()` is the `\(` here, the match ending one byte later:
// no part before it can take a `(`, so the two match the same callees.
static CALLEE: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    js_regex(r"^[A-Za-z_$][\w$]*(?:\s*\.\s*[A-Za-z_$][\w$]*)*\s*(?:<[^()]*>)?\s*\(")
});
// What may follow the last argument list: a type assertion.
static ASSERTION: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| js_regex(r"^(?:\s+(?:as|satisfies)\s(?s:.)*)?$"));

/// `observer(Login)`, `React.memo(Login)`, `connect(mapState)(Login)`, `withTranslation()(withRouter(Login))`: the
/// last argument list's lone argument, or a component ahead of the options after it (`React.memo(TableBody,
/// areEqual)`), past a type assertion on the call (`as typeof Login`). `None` for `connect(mapState, mapDispatch)`,
/// which hands over no component yet, and for anything that is not such a call.
pub fn wrapped_name(expression: &str) -> Option<String> {
    let s = js_trim(expression);
    let callee = CALLEE.as_ref().ok()?.find(s)?;
    let b = s.as_bytes();
    let mut end = callee.end() - 1;
    let mut args: Vec<&str> = Vec::new();
    let mut open = end;
    while b.get(open) == Some(&b'(') {
        let close = match_bracket(s, open)?;
        args = top_level_items(&s[open + 1..close]);
        end = close + 1;
        open = skip_js_space(s, end);
    }
    if !ASSERTION.as_ref().ok()?.is_match(&s[end..]) {
        return None;
    }
    let first = args.first().copied().unwrap_or("");
    if args.len() > 1 && !first.as_bytes().first().is_some_and(u8::is_ascii_uppercase) {
        return None;
    }
    if is_identifier(first) {
        return Some(first.to_string());
    }
    if first.is_empty() {
        return None;
    }
    wrapped_name(first)
}
