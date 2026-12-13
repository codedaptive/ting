//! `member_in_hierarchy`: the member a name reaches in a Pascal class or its ancestors.

use resolve_base_model::context::ResolutionContext;
use shared_model::{Node, NodeKind};

use crate::ancestors_of::ancestors_of;
use resolve_pascal_outline::{PascalMemo, needs_arguments, pascal_named};
use crate::owner_of::owner_of;

/// What a class declares as its members (the fork's `MEMBER_KINDS`, pascal-scope.ts:64).
fn is_member_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Method | NodeKind::Field | NodeKind::Property | NodeKind::Constant | NodeKind::Variable
    )
}

/// The member named `lower` of the nearest class in `cls`'s hierarchy (see `ancestors_of`) that declares one in its
/// own file, a parameterless overload before the others; `None` when no class of the hierarchy declares it (the
/// fork's `memberInHierarchy`, pascal-scope.ts:767-790).
pub fn member_in_hierarchy(cls: &Node, lower: &str, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> Option<Node> {
    let key = format!("{}|{lower}", cls.id);
    let hit = memo.hierarchy.borrow().get(&key).cloned();
    if let Some(hit) = hit {
        return hit;
    }
    let candidates: Vec<&Node> = pascal_named(lower, ctx, memo).iter().filter(|n| is_member_kind(n.kind)).collect();
    let mut found = None;
    if !candidates.is_empty() {
        for c in ancestors_of(cls, ctx, memo).iter() {
            let owner = c.qualified_name.to_lowercase();
            let members: Vec<&Node> =
                candidates.iter().copied().filter(|n| n.file_path == c.file_path && owner_of(n) == owner).collect();
            if let Some(&first) = members.first() {
                found = Some(members.iter().copied().find(|n| !needs_arguments(n)).unwrap_or(first).clone());
                break;
            }
        }
    }
    memo.hierarchy.borrow_mut().insert(key, found.clone());
    found
}
