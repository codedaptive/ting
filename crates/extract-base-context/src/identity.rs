use crate::{ExtractorContext, NodeExtra};
use ::shared::{EdgeKind, NodeKind};
use ::tree_sitter::Node;
use extract_base_markup::bare_ref;
use extract_base_positions::WalkSource;

/// An index into `result.nodes`, never a graph ID or a syntax-node ID, so it never enters a `WalkedSyntaxIds`.
pub type ExtractedNodeIndex = usize;

impl ExtractorContext<'_> {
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
    pub fn compose_receiver_qualified_name(&self, receiver: &str, name: &str) -> String {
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

    /// Returns the index of the stored node so hooks can extend it without holding a mutable borrow across a walk.
    pub fn create_node(&mut self, kind: NodeKind, name: &str, syntax: Node, extra: NodeExtra) -> Option<ExtractedNodeIndex> {
        self.create_node_with_target(kind, name, syntax, extra, true)
    }

    /// A reference from the current semantic scope, positioned on its syntax rather than its target.
    pub fn add_ref(&mut self, name: String, kind: EdgeKind, syntax: Node) {
        let Some(from) = self.node_stack.last() else {
            return;
        };
        let (line, column) = self.position(self.layer.start_position(syntax).row, self.layer.start_byte(syntax));
        self.result
            .unresolved_references
            .push(bare_ref(from, name, kind, line, column));
    }

    /// Convert a zero-based native row and absolute UTF-8 byte offset of the source to a one-based line and zero-based UTF-16 column.
    pub fn position(&self, row: usize, byte: usize) -> (u32, u32) {
        (
            u32::try_from(row + 1).unwrap_or(u32::MAX),
            ::kernel::textutil::col16(self.source, &self.line_starts, row, byte),
        )
    }
}

/// The context's source paired with its position layer.
impl<'a> ExtractorContext<'a> {
    /// The walked source and the layer for the walker tree's positions, copied out so the result never borrows
    /// the context.
    pub fn walk_source(&self) -> WalkSource<'a> {
        WalkSource {
            text: self.source,
            layer: self.layer,
        }
    }
}
