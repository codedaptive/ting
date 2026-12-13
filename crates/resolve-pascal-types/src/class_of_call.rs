//! `class_of_call`: the class whose method makes a Pascal call.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Node, NodeKind};

use resolve_pascal_units::class_by_qualified_name;
use resolve_pascal_routines::class_of_routine;
use crate::header_class_at::header_class_at;
use resolve_pascal_outline::PascalMemo;

/// The class the nearest method header above the call names in the text (`procedure TFoo.Bar;`, see
/// `header_class_at`), which holds where the tree had errors and gave the code to the file or to a routine that
/// swallowed the ones after it; else the class of the method the reference comes from (the fork's `classOfCall`,
/// pascal-scope.ts:277-289).
pub fn class_of_call(r: &UnresolvedRef, ctx: &dyn ResolutionContext, memo: &PascalMemo) -> Option<Node> {
    let written = header_class_at(&r.file_path, r.line, ctx, memo)
        .and_then(|qn| class_by_qualified_name(&qn, &r.file_path, ctx, memo));
    written.or_else(|| {
        ctx.get_node_by_id(&r.from_node_id)
            .filter(|routine| routine.kind == NodeKind::Method)
            .and_then(|routine| class_of_routine(&routine, ctx, memo))
    })
}
