//! `parse_vue_path_object`: the href of a `{ path: '/', query }` destination (fork frameworks/vue-router.ts:321-328).

use shared_text::is_js_whitespace as is_js_space;
use resolve_framework_href::{HrefLiteral, read_string_at, to_href};
use regex::Regex;
use std::sync::LazyLock;

/// :325: a `path:` key followed by a quote or backtick; Vue's object destination says `path`, not `pathname`.
static PATH_KEY: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| Regex::new(r#"\bpath\s*:\s*['"`]"#));

/// The href of the literal after the first `path:` key of an object expression; `None` for anything that is not an
/// object, has no such key, or whose literal is no href.
pub(crate) fn parse_vue_path_object(expr: &str) -> Option<HrefLiteral> {
    let args = expr.trim_matches(is_js_space);
    if !args.starts_with('{') {
        return None;
    }
    let key = PATH_KEY.as_ref().ok()?.find(args)?;
    to_href(read_string_at(args, key.end() - 1).as_deref())
}
