//! `is_import_binding`: is a member call's receiver one of the file's imports?

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::UnresolvedRef;

/// Whether the root of `receiver` (`CameraManager` in `CameraManager.isAvailableAsync`) is a local name the calling
/// file imports (fork `isImportBinding`, name-matcher.ts:25624-25627). Such a receiver is another module's value, so a
/// by-name guess never takes a method declared in the calling file (`method_name_candidates`), and a bare runtime
/// global the file imports is no built-in (`is_js_built_in_or_external`).
pub fn is_import_binding(
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
) -> bool {
    let root = receiver.split('.').next().unwrap_or(receiver);
    imports
        .file_imports(ctx, &r.file_path, r.language)
        .iter()
        .any(|m| m.local_name == root)
}
