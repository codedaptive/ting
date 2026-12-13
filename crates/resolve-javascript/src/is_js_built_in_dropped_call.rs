//! `is_js_built_in_dropped_call`: is a JS-family reference a library call the driver drops?

use resolve_call_syntax::is_js_family;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;

/// Whether `r` is a common JS library call the driver drops before any matching (fork `isBuiltInOrExternal`,
/// index.ts:3764-3767): a JS-family or ArkTS reference whose name starts `console.`, `Math.` or `JSON.`, so a
/// project `log` is never bound for `console.log`.
pub fn is_js_built_in_dropped_call(r: &UnresolvedRef) -> bool {
    (is_js_family(r.language) || r.language == Language::Arkts)
        && ["console.", "Math.", "JSON."]
            .iter()
            .any(|prefix| r.reference_name.starts_with(prefix))
}
