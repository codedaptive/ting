//! `type_parameter_bound`: what a type parameter of the declarations around a call is bounded by.

use crate::is_member_class_kind::is_member_class_kind;
use crate::type_parameter_bound_in::type_parameter_bound_in;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;
use shared_model::NodeKind;

/// `type_parameter_bound_in` over the classes, methods and functions of the reference's file whose lines hold it (fork
/// `typeParameterBound`): a receiver typed `T` in `class Test<T extends Ctx>` calls `Ctx`'s methods; `Some(None)` for a
/// parameter with no named bound; `None` when `type_name` is no type parameter there.
pub fn type_parameter_bound(
    type_name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<Option<String>> {
    let around: Vec<Node> = ctx
        .get_nodes_in_file(&r.file_path)
        .into_iter()
        .filter(|n| n.start_line <= r.line && n.end_line >= r.line)
        .filter(|n| {
            is_member_class_kind(n.kind) || matches!(n.kind, NodeKind::Method | NodeKind::Function)
        })
        .collect();
    type_parameter_bound_in(type_name, &around, ctx)
}
