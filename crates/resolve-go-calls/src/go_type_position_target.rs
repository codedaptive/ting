//! `go_type_position_target`: what a Go type position names.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use shared_model::Language;

use resolve_go_packages::{go_import_package_dir, go_package_dir, go_package_types, is_go_type_kind};
use resolve_go_qualifiers::go_ref_qualification;
use resolve_go_memo::GoMemo;
use resolve_rank::prefer_call_site_file;

/// What a Go type position (a parameter or result type, a composite literal's type) names: a type of the package Go
/// reads it from (fork `goTypePositionTarget`, `src/resolution/name-matcher.ts:3190-3215`). That package is the one
/// a dotted name's qualifier imports, the one a bare name's line writes it through, or for a name written bare the
/// file's own (or a project package it dot-imports, `GoPackages::bare_type_dir`). A type answer is kept when written
/// through a package, or when it is that package's. Otherwise the answer moves to that package's type of the name
/// (one in `r`'s file first); with none there, a type answer is kept and a method or function answer is dropped.
/// A bare name only a package from outside the project can give drops the answer. A target missing from the
/// context or of another language keeps it.
pub fn go_type_position_target(
    mut found: ResolvedRef,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &GoMemo,
) -> Option<ResolvedRef> {
    let Some(target) = ctx.get_node_by_id(&found.target_node_id) else {
        return Some(found);
    };
    if target.language != Language::Go {
        return Some(found);
    }
    let is_type = is_go_type_kind(target.kind);
    let (qualifier, name) = match r.reference_name.rsplit_once('.') {
        Some((qualifier, name)) => (Some(qualifier), name),
        None => (None, r.reference_name.as_str()),
    };
    let mut bare = false;
    let pkg_dir = match qualifier {
        Some(qualifier) => go_import_package_dir(ctx, &memo.packages, qualifier, &r.file_path).flatten(),
        None => {
            let q = go_ref_qualification(r, ctx, memo);
            bare = q.written.is_none();
            if bare {
                Some(memo.packages.bare_type_dir(ctx, name, &r.file_path)?)
            } else {
                q.imported.and_then(|i| memo.packages.package_dir(ctx, &i.source, &r.file_path))
            }
        }
    };
    if is_type && (!bare || pkg_dir.as_deref() == Some(go_package_dir(&target.file_path).as_str())) {
        return Some(found);
    }
    let types = pkg_dir.map_or_else(Vec::new, |dir| go_package_types(ctx, name, &dir));
    match prefer_call_site_file(types, &r.file_path).into_iter().next() {
        Some(own) => {
            found.target_node_id = own.id;
            Some(found)
        }
        None => is_type.then_some(found),
    }
}
