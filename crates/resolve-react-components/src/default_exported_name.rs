//! `default_exported_name`: the name a module's default export carries (4fdda779 frameworks/react.ts:622-636).

use std::sync::LazyLock;

use regex::Regex;

use resolve_react_bindings::js_regex;
use resolve_react_bindings::statement_end;
use resolve_react_loaders::wrapped_name;

static EXPORT_DEFAULT: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| js_regex(r"\bexport\s+default\s+"));
static DECLARED: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| js_regex(r"^(?:async\s+)?(?:function\s*\*?\s*|class\s+)([A-Za-z_$][\w$]*)"));
static BINDING: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| js_regex(r"^([A-Za-z_$][\w$]*)(?:[ \t]*(?:;|\r?\n|$)|\s+(?:as|satisfies)\s)"));

/// `export default Login`, `export default function Login`, `export default class Login`, `export default Login as
/// FC`, or the component a wrapper call hands over (`observer(Login)`, `connect(mapState)(Login)`). Read at the
/// first `export default`; `None` when there is none or it names nothing.
pub(crate) fn default_exported_name(source: &str) -> Option<String> {
    let at = EXPORT_DEFAULT.as_ref().ok()?.find(source)?;
    let rest = &source[at.end()..];
    let named = DECLARED
        .as_ref()
        .ok()?
        .captures(rest)
        .or_else(|| BINDING.as_ref().ok()?.captures(rest));
    match named {
        Some(caps) => Some(caps[1].to_string()),
        None => wrapped_name(&rest[..statement_end(rest, 0, false)]),
    }
}
