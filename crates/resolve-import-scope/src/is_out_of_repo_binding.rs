//! `is_out_of_repo_binding`: whether a file binds a name by importing it from a package outside the repository.

use crate::is_out_of_repo_import::is_out_of_repo_import;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::UnresolvedRef;

/// Whether `r`'s file has an import mapping (read once per file through `imports`) whose local name is `name` and
/// whose source `is_out_of_repo_import` calls a package's: `request` in `var request = require('supertest')` with
/// supertest declared, `path` from the Node built-in (fork `isOutOfRepoBinding`, name-matcher.ts:25652-25657). It does
/// not read the fork's dynamic `import()` bindings (`dynamicImportSource`) nor, for an `imports` reference, a barrel's
/// re-export source (`reExportSource`).
pub fn is_out_of_repo_binding(
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
) -> bool {
    imports
        .file_imports(ctx, &r.file_path, r.language)
        .iter()
        .find(|m| m.local_name == name)
        .is_some_and(|m| is_out_of_repo_import(ctx, imports.config(), &m.source, &r.file_path, r.language))
}
