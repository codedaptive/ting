//! `ts_outside_type_declaration`: the project file declaring a package's module, for a type imported from it.

use crate::js_leading_identifier::js_leading_identifier;
use resolve_import_scope::is_out_of_repo_import;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::ResolutionContext;
use resolve_base_resolver::JsImportResolver;
use resolve_base_model::types::same_language_family;
use resolve_base_model::types::UnresolvedRef;

/// For a type written as `written` (simple name `type_name`) whose first identifier the call's file imports from a
/// package outside the project (fork `tsOutsideTypeDeclaration`, name-matcher.ts:30952-30978): the file of the first
/// node named `type_name` in the reference's language family whose text declares that package's module (`declare
/// module 'pkg'` or `"pkg"`, a `node:` import being its bare module's), as `Some(Some(file))`; `Some(None)` when no
/// such file exists, so the type has no project method. `None` when the type is not imported from outside the
/// project: no binding, or one `is_out_of_repo_import` does not call a declared package's. The package check reads the
/// run's project configuration, the one `imports` holds (the fork's resolver-held config, index.ts:461, :485).
pub(crate) fn ts_outside_type_declaration(
    written: &str,
    type_name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
) -> Option<Option<String>> {
    let head = js_leading_identifier(written.trim())?;
    let mappings = imports.file_imports(ctx, &r.file_path, r.language);
    let binding = mappings.iter().find(|m| m.local_name == head)?;
    if !is_out_of_repo_import(ctx, imports.config(), &binding.source, &r.file_path, r.language) {
        return None;
    }
    // The fork's `(['"])…\1` backreference, which Rust's regex lacks, as one alternative per quote kind.
    let pkg = ::regex::escape(binding.source.strip_prefix("node:").unwrap_or(&binding.source));
    let declares = cached_regex(&format!(
        r#"(?-u:\b)declare\s+module\s+(?:'(?:node:)?{pkg}'|"(?:node:)?{pkg}")"#
    ))?;
    Some(
        ctx.get_nodes_by_name(type_name)
            .into_iter()
            .filter(|n| same_language_family(n.language, r.language))
            .find(|n| ctx.read_file(&n.file_path).is_some_and(|text| declares.is_match(&text)))
            .map(|n| n.file_path),
    )
}
