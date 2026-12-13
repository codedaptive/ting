//! `gate_swift_type_target`: check a resolved type target against what the site wrote.

use resolve_swift_paths::is_type_kind;
use resolve_type_memo::SwiftMemo;
use resolve_swift_types::SwiftTypes;
use resolve_swift_paths::written_path;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::is_inheritance_ref;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::ReferenceKind;

/// A Swift reference's resolved type target, checked against what the site wrote: an extension moves to the
/// declaration it extends, a qualified name to the type on that path, and a bare name of a nested type out of its scope
/// to one in scope; or the reference is left unresolved.
///
/// A supertype written with a qualifier none of whose segments names a project type (`struct Y: Swift.Error`,
/// `class Z: Foundation.Operation`) names an external module's type: Swift never lets a project type be named through
/// another module's qualifier. The extraction cannot tell a module from a type, so the entry gets no target rather than
/// a wrong one. Supertype refs only: a type annotation or a call keeps `fits_path`'s reading.
pub fn gate_swift_type_target(
    result: Option<ResolvedRef>,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &SwiftMemo,
) -> Option<ResolvedRef> {
    let found = result?;
    if r.language != Language::Swift || r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports) {
        return Some(found);
    }
    let Some(target) = ctx.get_node_by_id(&found.target_node_id) else {
        return Some(found);
    };
    if target.language != Language::Swift || !is_type_kind(target.kind) {
        return Some(found);
    }
    let types = SwiftTypes::new(ctx, memo);
    let from = ctx.get_node_by_id(&r.from_node_id);
    // An inheritance entry's ref is its dotted path from the parse tree (`Kit.Runner`): its qualifier is taken as is.
    let written = if is_inheritance_ref(r) {
        r.reference_name.clone()
    } else {
        types.written_name(r)
    };
    if is_inheritance_ref(r) && written.contains('.') {
        let mut qualifier: Vec<&str> = written.split('.').collect();
        qualifier.pop();
        if !qualifier.iter().any(|seg| types.names_a_type(seg)) {
            return None;
        }
    }
    if !types.is_extension(&target) {
        let fits = if written.contains('.') {
            written_path(&written, &target.name).is_none_or(|path| types.fits_path(&target, &path))
        } else {
            types.bare_scope_depth(&target, from.as_ref()).is_some()
        };
        if fits {
            return Some(found);
        }
    }
    let declared = types.declaration_for(&target.name, &written, r, from.as_ref(), None)?;
    if declared.id == found.target_node_id {
        Some(found)
    } else {
        Some(ResolvedRef {
            target_node_id: declared.id,
            ..found
        })
    }
}
