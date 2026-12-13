//! `parent_path`: the type path a nested type is declared in.

use shared_model::Node;

/// The type path a nested type is declared in (`AccountsListViewModel` for `AccountsListViewModel::State`), or `None`
/// at the top level. A framework resolver's node is named after its file (`Sources/App/Home.swift::Home`), not a
/// scope: it has no parent.
pub fn parent_path(node: &Node) -> Option<&str> {
    let sep = node.qualified_name.rfind("::").filter(|&s| s > 0)?;
    let parent = &node.qualified_name[..sep];
    (!parent.contains('/') && !parent.ends_with(".swift")).then_some(parent)
}
