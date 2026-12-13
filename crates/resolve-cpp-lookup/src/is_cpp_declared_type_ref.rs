//! `is_cpp_declared_type_ref`: whether a reference names the type a C or C++ member or alias is declared with.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{EdgeKind, Language, NodeKind, ReferenceKind};

/// Whether `r` is a C or C++ `references` edge written by a class, struct, union or alias (fork
/// `isCppDeclaredTypeRef`, cpp-supertypes.ts:93-97). Extraction writes no other `references` from these holders: a
/// value read is its function's.
pub fn is_cpp_declared_type_ref(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    if r.reference_kind != ReferenceKind::Edge(EdgeKind::References)
        || !matches!(r.language, Language::C | Language::Cpp)
    {
        return false;
    }
    ctx.get_node_by_id(&r.from_node_id).is_some_and(|holder| {
        matches!(holder.language, Language::C | Language::Cpp)
            && matches!(
                holder.kind,
                NodeKind::Class | NodeKind::Struct | NodeKind::Union | NodeKind::TypeAlias
            )
    })
}
