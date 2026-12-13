//! `vue_nav_verb`: the verb of a Vue navigation call (fork frameworks/vue-router.ts:296-310).

use regex::Regex;
use std::sync::LazyLock;

/// :303: `router.push` / `.replace` with an optional `this.` and `$` (the Options API), or Nuxt's `navigateTo`. A
/// bare `push` is an array's, so the receiver must name a router.
static NAV_CALL: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"^(?:this\.)?\$?router\.(?:push|replace)$|^navigateTo$"));

/// `push`, `replace` or `navigateTo` for a navigation call's name (the text after its last `.`); `None` for any
/// other name.
pub(crate) fn vue_nav_verb(name: &str) -> Option<&str> {
    if !NAV_CALL.as_ref().ok()?.is_match(name) {
        return None;
    }
    Some(name.rsplit('.').next().unwrap_or(name))
}
