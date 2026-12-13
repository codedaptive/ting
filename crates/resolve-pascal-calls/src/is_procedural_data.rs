//! `is_procedural_data`: whether Pascal data holds a routine.

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

use resolve_pascal_types::declared_type_text;
use resolve_pascal_routines::routine_type_verdict;
use resolve_pascal_outline::PascalMemo;

/// Whether the data's declared type (see `declared_type_text`) is a routine's: one written in place (`FProc:
/// procedure of object`), a project type declared as one (`TOnLog = procedure(...) of object;`), or a name the RTL's
/// names say is one (`TNotifyEvent`, `TProc<T>`) (the fork's `isProceduralData` and `isProceduralTypeText`,
/// pascal-scope.ts:1110-1136).
pub fn is_procedural_data(node: &Node, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> bool {
    let hit = memo.procedural.borrow().get(&node.id).copied();
    if let Some(hit) = hit {
        return hit;
    }
    let procedural = routine_type_verdict(&declared_type_text(node, ctx), 0, ctx, memo) == Some(true);
    memo.procedural.borrow_mut().insert(node.id.clone(), procedural);
    procedural
}
