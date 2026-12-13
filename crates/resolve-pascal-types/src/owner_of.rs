//! `owner_of`: the qualified name of what declares a node.

use shared_model::Node;

/// The node's qualified name before its last `::`, lowercased (`TFoo::Bar` gives `tfoo`), or `""` for a top-level
/// one (the fork's `ownerOf`, pascal-scope.ts:762-765).
pub fn owner_of(node: &Node) -> String {
    let qn = &node.qualified_name;
    qn.rfind("::").map_or_else(String::new, |cut| qn[..cut].to_lowercase())
}
