use crate::ExtractorContext;
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Scope entry shared by default extraction and language hooks.
    pub fn push_scope(&mut self, node_id: String) {
        self.node_stack.push(node_id);
    }

    /// Scope exit after a declaration's children or executable body.
    pub fn pop_scope(&mut self) {
        self.node_stack.pop();
    }

    /// Only the current semantic owner classifies functions as members; a file or a namespace does not.
    pub fn inside_class(&self) -> bool {
        self.node_stack
            .last()
            .and_then(|id| self.result.nodes.iter().find(|n| n.id == *id))
            .is_some_and(|n| {
                matches!(
                    n.kind,
                    NodeKind::Class
                        | NodeKind::Struct
                        | NodeKind::Union
                        | NodeKind::Interface
                        | NodeKind::Trait
                        | NodeKind::Enum
                        | NodeKind::Module
                        | NodeKind::EnumMember
                )
            })
    }

    /// The main visitor over a node's named children in source order.
    pub fn visit_named_children(&mut self, node: Node) {
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            self.visit_node(child);
        }
    }

    /// Visits `node` through the declaration dispatcher (the custom hook, then the declaration ladder), as the
    /// fork's `ctx.visitNode` does: tree-sitter.ts:2286 binds it to `visitNode` (tree-sitter.ts:1539). For a hook
    /// that handles a node and walks only some of its children.
    pub fn visit_from_hook(&mut self, node: Node) {
        self.visit_node(node)
    }

    /// Records the root in the innermost hook frame, so that hook's fallback capture scan skips what was executed
    /// here, then always walks it: an explicit second walk records its calls again. Outside a hook frame the walk
    /// still runs but no root is recorded for the fallback scan.
    pub fn walk_initializer(&mut self, node: Node, function_id: &str) {
        if let Some(frame) = self.hook_frames.last_mut() {
            frame.walked.insert(node.id());
        }
        self.visit_function_body(node, function_id);
    }

    /// Walks `body` under the caller-selected scope; `_function_id` documents the owner and pushes nothing. This is
    /// not the declaration dispatcher: it never calls the custom `visit_node` hook, and plain locals, aliases and
    /// fields mint no node.
    pub fn visit_function_body(&mut self, body: Node, _function_id: &str) {
        self.visit_body_node(body, None);
    }
}
