//! `read_through`: a VB.NET read of a member through its type's name, linked to the member and the type.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{AlsoTarget, ResolvedBy, ResolvedRef, UnresolvedRef};
use shared_model::Node;

/// A read of `member` through one of `owners`, the parts of the type the receiver names (fork `readThrough`,
/// vbnet-receivers.ts:1563-1588): the member at `confidence` by qualified name, with the type as a second target
/// unless the read is written inside that type, which does not depend on itself. The type is the owner in the
/// member's file, else the first; the read is inside it when the reading node is the owner, or its lowercased qualified
/// name is the owner's or starts with `<owner>::`. `None` when the member is the reading node, or there is no owner.
pub(crate) fn read_through(
    member: &Node,
    owners: &[Node],
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    confidence: f64,
) -> Option<ResolvedRef> {
    if member.id == r.from_node_id {
        return None;
    }
    let owner = owners
        .iter()
        .find(|o| o.file_path == member.file_path)
        .or_else(|| owners.first())?;
    let own = owner.qualified_name.to_lowercase();
    let inside = owner.id == r.from_node_id
        || ctx.get_node_by_id(&r.from_node_id).is_some_and(|from| {
            let from = from.qualified_name.to_lowercase();
            from == own || from.starts_with(&format!("{own}::"))
        });
    let mut read = ResolvedRef::new(r, &member.id, confidence, ResolvedBy::QualifiedName);
    if !inside {
        read.also_targets.push(AlsoTarget {
            target_node_id: owner.id.clone(),
            metadata: None,
        });
    }
    Some(read)
}
