//! `go_dot_imported_supertype`: what a bare Go embedding names when a dot import declares it.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};

use resolve_go_packages::{go_package_dir, go_package_types};
use resolve_base_text::is_ascii_identifier;
use crate::go_ref_qualification::go_ref_qualification;
use resolve_go_memo::GoMemo;
use resolve_rank::prefer_call_site_file;

/// What a Go embedding written bare (`*Manager`) names when its file's own package does not declare the name (fork
/// `goDotImportedSupertype`, `src/resolution/name-matcher.ts:26800-26809`): the type of the project package the file
/// dot-imports that does (`GoPackages::bare_type_dir`; one in `r`'s file first), kept as it is when the answer is
/// already that package's; nothing when only a package from outside the project can give the name. A dotted or
/// written-through name, or one the own package declares, keeps the answer.
pub fn go_dot_imported_supertype(
    mut found: ResolvedRef,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &GoMemo,
) -> Option<ResolvedRef> {
    let name = r.reference_name.as_str();
    if !is_ascii_identifier(name) {
        return Some(found);
    }
    let dir = memo.packages.bare_type_dir(ctx, name, &r.file_path);
    if dir.as_deref() == Some(go_package_dir(&r.file_path).as_str())
        || go_ref_qualification(r, ctx, memo).written.is_some()
    {
        return Some(found);
    }
    let dir = dir?;
    let target = ctx.get_node_by_id(&found.target_node_id);
    if target.is_some_and(|t| go_package_dir(&t.file_path) == dir) {
        return Some(found);
    }
    if let Some(imported) = prefer_call_site_file(go_package_types(ctx, name, &dir), &r.file_path).into_iter().next() {
        found.target_node_id = imported.id;
    }
    Some(found)
}
