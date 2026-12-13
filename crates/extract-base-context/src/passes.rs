//! The walker supplies these passes so hooks can enter them again with the current file's state.

use crate::ExtractorContext;
use shared::NodeKind;
use tree_sitter::Node;

pub struct Passes {
    pub visit_node: fn(&mut ExtractorContext, Node),
    pub visit_body_node: fn(&mut ExtractorContext, Node, Option<Node>),
    pub extract_callable: fn(&mut ExtractorContext, Node, NodeKind, Option<Node>),
    pub extract_import: fn(&mut ExtractorContext, Node),
    pub extract_call: fn(&mut ExtractorContext, Node),
    pub extract_local_object: fn(&mut ExtractorContext, Node) -> bool,
    pub extract_type_annotations_for: fn(&mut ExtractorContext, Node, &str),
    pub extract_type_refs_from_subtree_for: fn(&mut ExtractorContext, Node, &str),
    pub extract_inheritance: fn(&mut ExtractorContext, Node),
    pub extract_decorators: fn(&mut ExtractorContext, Node, usize),
    pub extract_anonymous_class: fn(&mut ExtractorContext, Node) -> bool,
    pub extract_instantiation: fn(&mut ExtractorContext, Node),
}

impl ExtractorContext<'_> {
    /// Nothing is visited once the context's cancel token is set. An error-recovered C++ file with a successful
    /// brace scan is walked in brace scopes; others dispatch directly.
    pub fn visit_node(&mut self, node: Node) {
        (self.passes.visit_node)(self, node)
    }

    pub(crate) fn visit_body_node(&mut self, node: Node, parent: Option<Node>) {
        (self.passes.visit_body_node)(self, node, parent)
    }

    /// `owned_key` names an owned object member (f2b04c92 `nameOverride`). Otherwise use the syntax name,
    /// falling back for anonymous function values to a variable declarator or CommonJS export assignment.
    pub fn extract_callable(&mut self, node: Node, kind: NodeKind, owned_key: Option<Node>) {
        (self.passes.extract_callable)(self, node, kind, owned_key)
    }

    pub fn extract_import(&mut self, node: Node) {
        (self.passes.extract_import)(self, node)
    }

    pub fn extract_call(&mut self, node: Node) {
        (self.passes.extract_call)(self, node)
    }

    pub fn extract_local_object(&mut self, node: Node) -> bool {
        (self.passes.extract_local_object)(self, node)
    }

    pub(crate) fn extract_type_annotations_for(&mut self, node: Node, owner_id: &str) {
        (self.passes.extract_type_annotations_for)(self, node, owner_id)
    }

    pub(crate) fn extract_type_refs_from_subtree_for(&mut self, node: Node, owner_id: &str) {
        (self.passes.extract_type_refs_from_subtree_for)(self, node, owner_id)
    }

    /// The same references from the active scope's owner.
    pub fn extract_inheritance(&mut self, node: Node) {
        (self.passes.extract_inheritance)(self, node)
    }

    /// Decorators written as the declaration's children (Java/Kotlin/C# annotations inside its `modifiers` too) and
    /// as the decorator siblings right before it, each a `decorates` ref from the node at `index`, named by its last
    /// segment without generic arguments. The sibling scan starts at the language's declaration wrapper, steps over
    /// the kinds the language asks it to, and stops at the first other sibling, so an earlier declaration's decorators
    /// never leak in. A C# `attribute_list` is not read.
    pub fn extract_decorators(&mut self, declaration: Node, index: usize) {
        (self.passes.extract_decorators)(self, declaration, index)
    }

    pub fn extract_anonymous_class(&mut self, node: Node) -> bool {
        (self.passes.extract_anonymous_class)(self, node)
    }

    pub fn extract_instantiation(&mut self, node: Node) {
        (self.passes.extract_instantiation)(self, node)
    }
}
