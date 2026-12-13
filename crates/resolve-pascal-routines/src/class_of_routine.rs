//! `class_of_routine`: the class a Pascal method belongs to.

use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, Node, NodeKind};

use crate::is_class_kind::is_class_kind;
use resolve_pascal_outline::{PascalMemo, longest_declaration};

/// The Pascal class its qualified name's owner names (`TFoo` for `TFoo::Bar`), the one declared in the method's own
/// file first, the longest declaration of each; `None` for anything but a method (the fork's `classOfRoutine`,
/// pascal-scope.ts:725-735).
pub fn class_of_routine(routine: &Node, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> Option<Node> {
    if routine.kind != NodeKind::Method {
        return None;
    }
    let hit = memo.class_of_routine.borrow().get(&routine.id).cloned();
    if let Some(hit) = hit {
        return hit;
    }
    let qn = &routine.qualified_name;
    let owner = &qn[..qn.rfind("::").unwrap_or(0)];
    let candidates: Vec<Node> = if owner.is_empty() {
        Vec::new()
    } else {
        ctx.get_nodes_by_qualified_name(owner)
            .into_iter()
            .filter(|n| n.language == Language::Pascal && is_class_kind(n.kind))
            .collect()
    };
    let cls = longest_declaration(candidates.iter().filter(|n| n.file_path == routine.file_path))
        .or_else(|| longest_declaration(&candidates))
        .cloned();
    memo.class_of_routine.borrow_mut().insert(routine.id.clone(), cls.clone());
    cls
}
