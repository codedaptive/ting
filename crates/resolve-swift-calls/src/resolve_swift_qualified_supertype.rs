//! `resolve_swift_qualified_supertype`: a qualified Swift inheritance entry, `class QC: Kit.Runner`.

use resolve_type_memo::SwiftMemo;
use resolve_swift_types::SwiftTypes;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;

/// A qualified Swift inheritance entry whose ref is the dotted path the parse tree gives (`Kit.Runner`): the project's
/// own declaration of the type on that path (`declaration_for`, by the last segment), or `None` (fork
/// `resolveSwiftQualifiedSupertype`). `resolve_one`'s gates still run on the answer: `gate_swift_type_target` drops it
/// when no qualifier segment names a project type.
pub fn resolve_swift_qualified_supertype(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &SwiftMemo,
) -> Option<ResolvedRef> {
    let t = SwiftTypes::new(ctx, memo);
    let name = &r.reference_name;
    let last = &name[name.rfind('.').map_or(0, |d| d + 1)..];
    let from = ctx.get_node_by_id(&r.from_node_id);
    let decl = t.declaration_for(last, name, r, from.as_ref(), None)?;
    Some(ResolvedRef::new(
        r,
        &decl.id,
        0.9,
        ResolvedBy::QualifiedName,
    ))
}
