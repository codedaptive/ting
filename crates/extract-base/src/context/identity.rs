use shared_model::NodeKind;
use crate::context::NativeWalker;

/// An index into `result.nodes`, never a graph ID or a syntax-node ID, so it never enters a `WalkedSyntaxIds`.
pub type ExtractedNodeIndex = usize;

impl NativeWalker<'_> {
    /// C++ namespaces lead; an owner with a written scope or object path replaces everything before it,
    /// since that path already carries its own scope.
    pub(crate) fn build_qualified_name(&self, name: &str) -> String {
        let mut parts: Vec<&str> = self.namespace_prefix.iter().map(String::as_str).collect();
        for id in &self.node_stack {
            if let Some(path) = self.object_path_owners.get(id) {
                parts.clear();
                parts.push(path);
                continue;
            }
            if let Some(node) = self.result.nodes.iter().find(|n| n.id == *id && n.kind != NodeKind::File) {
                parts.push(&node.name);
            }
        }
        parts.push(name);
        parts.join("::")
    }

    /// The receiver is spelled relative to the enclosing C++ namespaces and may re-spell part of them, so it is
    /// anchored at the first prefix segment it names: the prefix before that anchor, then the receiver.
    /// `namespace_prefix` is only ever non-empty for C++, so other receivers pass through unchanged.
    pub(crate) fn compose_receiver_qualified_name(&self, receiver: &str, name: &str) -> String {
        let base = format!("{receiver}::{name}");
        let head = receiver.split("::").next().unwrap_or(receiver);
        let anchor = self
            .namespace_prefix
            .iter()
            .position(|segment| segment == head)
            .unwrap_or(self.namespace_prefix.len());
        let prefix = &self.namespace_prefix[..anchor];
        if prefix.is_empty() {
            base
        } else {
            format!("{}::{base}", prefix.join("::"))
        }
    }
}
