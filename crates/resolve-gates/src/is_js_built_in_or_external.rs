//! `is_js_built_in_or_external`: is a JS-family reference the runtime's or a library's rather than the project's?

use resolve_javascript::is_js_built_in_dropped_call;
use resolve_javascript::is_react_hook;
use resolve_javascript::JS_BUILT_INS;
use resolve_javascript::is_import_binding;
use resolve_call_syntax::is_js_family;
use resolve_base_model::context::ResolutionContext;
use resolve_base_resolver::JsImportResolver;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;

/// Whether the driver drops `r` before any matching as a built-in or external name (fork `isBuiltInOrExternal`, JS
/// part, index.ts:3743-3771), for every reference kind. Only a JS-family or ArkTS reference qualifies, and then when
/// its name is a runtime global (`JS_BUILT_INS`) the calling file does not import under that name, an ArkTS resource
/// call (`$r`, `$rawfile`), a `console.`, `Math.` or `JSON.` call, or a React hook (imported or not).
pub fn is_js_built_in_or_external(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
) -> bool {
    if !is_js_family(r.language) && r.language != Language::Arkts {
        return false;
    }
    let name = r.reference_name.as_str();
    // Membership first: the file's imports are read only for a built-in name.
    (JS_BUILT_INS.contains(&name) && !is_import_binding(name, r, ctx, imports))
        || (r.language == Language::Arkts && matches!(name, "$r" | "$rawfile"))
        || is_js_built_in_dropped_call(r)
        || is_react_hook(name)
}
