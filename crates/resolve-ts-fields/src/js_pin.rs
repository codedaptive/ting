use crate::{ts_imported_type_file, ts_outside_type_declaration};
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use resolve_base_resolver::JsImportResolver;
use resolve_local_types::js_written_receiver_type;
use resolve_javascript::JS_BUILT_INS;

/// The fork's `TS_PRIMITIVE_TYPES` (js-builtins.ts:70-73): types only an annotation writes.
const TS_PRIMITIVE_TYPES: [&str; 12] = [
    "string", "number", "boolean", "bigint", "symbol", "void", "undefined", "null", "never", "unknown", "any",
    "object",
];



/// The file a TS/JS type is pinned to (fork name-matcher.ts:24793-24809): the file declaring what the call's file
/// imports under the type's written name (`new pino.Logger()` writes `pino.Logger`), else the project file declaring
/// the outside package the type is imported from: `Some((Some(file), builtin))`. `None` when the type is imported from a package
/// outside the project (one a `package.json` declares) that no project file declares: it has no project method.
/// `Some(None)` leaves the type unpinned. Both reads go through `imports`, the run's import resolver and its config.
pub(crate) fn js_pin(
    receiver: &str,
    type_name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
) -> Option<(Option<String>, bool)> {
    let builtin = JS_BUILT_INS.contains(&type_name) || TS_PRIMITIVE_TYPES.contains(&type_name);
    let written = js_written_receiver_type(receiver, type_name, r, ctx).unwrap_or_else(|| type_name.to_string());
    if let Some(file) = ts_imported_type_file(&written, r, ctx, imports) {
        return Some((Some(file), builtin));
    }
    match ts_outside_type_declaration(&written, type_name, r, ctx, imports) {
        Some(None) => None,
        outside => Some((outside.flatten(), builtin)),
    }
}
