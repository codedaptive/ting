//! `is_imported_module_receiver`: is a member call's receiver an imported module or an outside package's binding?

use resolve_import_scope::is_out_of_repo_import;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::UnresolvedRef;

/// Whether the root of `receiver` (`z` in `z.string`, `ns` in `ns.util.fn`) is an import binding of the calling file
/// that is a namespace import or comes from a package outside the repository (fork `isImportedModuleReceiver`,
/// name-matcher.ts:25553-25558). A namespace binding is the module object, whose members are its exports, never a
/// class's method; an outside package's binding names nothing in the project. Either way a by-name guess is wrong
/// (zod's `z.string()` bound 3,207 calls to a test helper's `string` in the fork before this gate, :25191-25196).
pub(crate) fn is_imported_module_receiver(
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
) -> bool {
    let root = receiver.split('.').next().unwrap_or(receiver);
    imports
        .file_imports(ctx, &r.file_path, r.language)
        .iter()
        .find(|m| m.local_name == root)
        .is_some_and(|binding| {
            binding.is_namespace
                || is_out_of_repo_import(ctx, imports.config(), &binding.source, &r.file_path, r.language)
        })
}
