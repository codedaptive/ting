//! `route_name_in_expression`: the route a `{ name: 'login' }` destination names (fork
//! frameworks/vue-router.ts:312-319).

use shared_text::is_js_whitespace as is_js_space;
use resolve_framework_href::read_string_at;
use regex::Regex;
use std::sync::LazyLock;

/// :316: a `name:` key followed by a quote or backtick.
static NAME_KEY: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| Regex::new(r#"\bname\s*:\s*['"`]"#));

/// The literal after the first `name:` key of an object expression; `None` for anything that is not an object, has
/// no such key, or whose value does not close.
pub(crate) fn route_name_in_expression(expr: &str) -> Option<String> {
    let args = expr.trim_matches(is_js_space);
    if !args.starts_with('{') {
        return None;
    }
    let key = NAME_KEY.as_ref().ok()?.find(args)?;
    read_string_at(args, key.end() - 1)
}
