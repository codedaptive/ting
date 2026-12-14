//! Common identity, span, metadata and containment for hook-created and default-dispatched symbols.

use extract_base_context::Walker as _;
use crate::context::{ExtractedNodeIndex, NativeWalker, NodeExtra};
use ::shared_model::{Language, NodeKind};
use ::tree_sitter::Node;
use crate::markup::{contains_edge, markup_node};

impl NativeWalker<'_> {
    /// Returns the index of the stored node so hooks can extend it without holding a mutable borrow across a walk.
    /// `value_target` false keeps the symbol out of the value-read targets but still records its reader extent:
    /// a local or path-owned object is not a file-level value.
    pub(crate) fn create_node_with_target(
        &mut self,
        kind: NodeKind,
        name: &str,
        syntax: Node,
        extra: NodeExtra,
        value_target: bool,
    ) -> Option<ExtractedNodeIndex> {
        if name.is_empty() {
            return None;
        }
        let (line, column) = self.position(self.state.layer.start_position(syntax).row, self.state.layer.start_byte(syntax));
        let id = self.ids.generate(self.file_path, kind.as_str(), name, line, column);
        let mut node = markup_node(
            id,
            kind,
            name,
            extra.qualified_name.unwrap_or_else(|| self.build_qualified_name(name)),
            self.file_path,
            self.extractor.language(),
            self.updated_at,
        );
        node.start_line = line;
        node.start_column = column;
        (node.end_line, node.end_column) = self.position(self.state.layer.end_position(syntax).row, self.state.layer.end_byte(syntax));
        if matches!(kind, NodeKind::Function | NodeKind::Method) {
            if let Some(body) = self.extractor.hooks().resolve_body(syntax, self.extractor.body_field()) {
                node.end_line = node
                    .end_line
                    .max(u32::try_from(self.state.layer.end_position(body).row + 1).unwrap_or(u32::MAX));
            }
        }
        node.docstring = extra.docstring;
        node.signature = extra.signature;
        node.visibility = extra.visibility;
        node.is_exported = extra.is_exported;
        node.is_async = extra.is_async;
        node.is_static = extra.is_static;
        node.is_abstract = extra.is_abstract;
        node.decorators = extra.decorators;
        node.type_parameters = extra.type_parameters;
        node.return_type = extra.return_type;
        // Symbol-level modifiers append after the captured decorators, in order (tree-sitter.ts:2146-2149).
        let modifiers = self.extractor.metadata().modifiers_in(syntax, &self.walk_source());
        if !modifiers.is_empty() {
            node.decorators.get_or_insert_with(Vec::new).extend(modifiers);
        }
        if self.extractor.language() == Language::Rust
            && matches!(kind, NodeKind::Struct | NodeKind::Union | NodeKind::Enum | NodeKind::Class)
        {
            self.rust_type_ids.insert(self.state.layer.start_byte(syntax), node.id.clone());
        }
        if let Some(parent) = self.state.node_stack.last() {
            self.state.result.edges.push(contains_edge(parent, &node.id));
        }
        let kept_target = (!value_target).then(|| self.dependencies.targets.get(name).cloned());
        self.capture_value_scope(kind, name, &node.id, syntax);
        match kept_target {
            Some(Some(target)) => {
                self.dependencies.targets.insert(name.into(), target);
            }
            Some(None) => {
                self.dependencies.targets.remove(name);
            }
            None => {}
        }
        self.state.result.nodes.push(node);
        Some(self.state.result.nodes.len() - 1)
    }
}
