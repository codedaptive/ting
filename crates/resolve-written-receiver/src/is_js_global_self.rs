//! `is_js_global_self`: whether a call's head ends with a JS `self` naming the global object (fork
//! `name-matcher.ts:4408-4411`).

use crate::is_browser_host_global::is_browser_host_global;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

/// Whether `head`, the code before a call's `.`, ends with a standalone `self` (the fork's
/// `/(?:^|[^\w$.])self$/`, ASCII `\w`) that the file uses only as the browser's global object.
pub(crate) fn is_js_global_self(head: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    head.strip_suffix("self").is_some_and(|rest| {
        !rest
            .chars()
            .next_back()
            .is_some_and(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '.'))
    }) && is_browser_host_global("self", r, ctx)
}
