//! `enclosing_declarations`: the declarations around a line.

use resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;
use ::shared_model::NodeKind;

/// The declarations that can carry type parameters.
const DECLARATION_KINDS: [NodeKind; 11] = [
    NodeKind::Class,
    NodeKind::Struct,
    NodeKind::Interface,
    NodeKind::Trait,
    NodeKind::Protocol,
    NodeKind::Enum,
    NodeKind::TypeAlias,
    NodeKind::Function,
    NodeKind::Method,
    NodeKind::Union,
    NodeKind::Module,
];

/// The nodes of `file_path` that can carry type parameters and span `line`, in the index's order.
pub(super) fn enclosing_declarations(
    file_path: &str,
    line: u32,
    ctx: &dyn ResolutionContext,
) -> Vec<Node> {
    ctx.shared_nodes_in_file(file_path)
        .iter()
        .filter(|n| {
            DECLARATION_KINDS.contains(&n.kind) && n.start_line <= line && n.end_line >= line
        })
        .cloned()
        .collect()
}
