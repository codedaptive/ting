//! `swift_extended_conformances`: conformances to a type the project only extends.

use resolve_swift_paths::is_type_kind;
use resolve_type_memo::SwiftMemo;
use resolve_swift_types::SwiftTypes;
use resolve_base_model::context::ResolutionContext;
use shared_model::Language;
use shared_model::Node;

/// The types a Swift type node's own declaration conforms to that the project only extends: `View` for
/// `struct HomeView: View` when `extension View {}` is all the index holds of it. Those conformances resolve to nothing
/// (an extension is not the type), yet the members the extensions add are the conformer's: the supertype walk reads
/// them from here. From the source, once per node: the resolved edges it would otherwise come from do not exist.
pub fn swift_extended_conformances(
    node: &Node,
    ctx: &dyn ResolutionContext,
    memo: &SwiftMemo,
) -> Vec<String> {
    if node.language != Language::Swift {
        return Vec::new();
    }
    if let Some(hit) = memo.conformances.get(&node.id) {
        return hit;
    }
    let types = SwiftTypes::new(ctx, memo);
    let names = types
        .declared_supertypes(node)
        .into_iter()
        .filter(|name| {
            let typed: Vec<Node> = ctx
                .get_nodes_by_name(name)
                .into_iter()
                .filter(|n| n.language == Language::Swift && is_type_kind(n.kind))
                .collect();
            !typed.is_empty() && typed.iter().all(|n| types.is_extension(n))
        })
        .collect();
    memo.conformances.put(node.id.clone(), names)
}
