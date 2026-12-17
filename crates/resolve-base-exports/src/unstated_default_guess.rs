//! `unstated_default_guess`: the default export of a module whose statement names no node.

use super::exported_nodes::exported_nodes;
use resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;
use ::shared_model::NodeKind;

/// The guess for a module whose statement names no node: its component, else its first exported function or class;
/// in a JS-family file never a member of an object, which `exported_nodes` leaves out.
pub fn unstated_default_guess(file: &str, ctx: &dyn ResolutionContext) -> Option<Node> {
    let exported = exported_nodes(file, ctx);
    let component = exported.iter().find(|n| n.kind == NodeKind::Component);
    let function_or_class = || {
        exported
            .iter()
            .find(|n| matches!(n.kind, NodeKind::Function | NodeKind::Class))
    };
    component.or_else(function_or_class).cloned()
}
