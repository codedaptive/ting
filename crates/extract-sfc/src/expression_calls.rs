//! `expression_calls`: the `callRegex` loop of the fork's Svelte and Astro `extractTemplateCalls`.

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_model::js::js_regex;

static CALL: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"\b([a-zA-Z_$][\w$.]*)\s*\(", ""));

/// Each `name(` in `expr` (a `js_view` of one template expression), in order, as the fork's
/// `/\b([a-zA-Z_$][\w$.]*)\s*\(/g` finds them: the callee as written (`cn`, `obj.method`) and the offset of its
/// match in `expr`. A name starting `$` after a non-word character matches from its first word character, as the
/// fork's `\b` gives it.
pub fn expression_calls(expr: &[u8]) -> Vec<(String, usize)> {
    let Some(re) = CALL.as_ref() else { return Vec::new() };
    re.captures_iter(expr)
        .filter_map(|caps| {
            let (whole, name) = (caps.get(0)?, caps.get(1)?);
            Some((String::from_utf8_lossy(name.as_bytes()).into_owned(), whole.start()))
        })
        .collect()
}
