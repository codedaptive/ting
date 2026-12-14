use extract_base_context::{ExtractorContext, LanguageHooks, NodeExtra};
use shared_model::NodeKind;
use tree_sitter::Node;

pub struct Consume {
    pub walk: bool,
}

impl LanguageHooks for Consume {
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        if node.kind() != "lexical_declaration" {
            return false;
        }
        if self.walk {
            let declarator = node.named_child(0).unwrap();
            let name = ctx.walk_source().node_text(declarator.child_by_field_name("name").unwrap());
            let index = ctx
                .create_node(NodeKind::Constant, name, declarator, NodeExtra::default())
                .unwrap();
            ctx.push_scope(ctx.result.nodes[index].id.clone());
            ctx.walk_initializer(declarator.child_by_field_name("value").unwrap(), "");
            ctx.pop_scope();
        }
        true
    }
}

pub struct HandleOuter;

impl LanguageHooks for HandleOuter {
    fn extract_call(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        ctx.walk_source().node_text(node).starts_with("outer(")
    }
}

/// Model a file whose first top-level declaration is the only one in scope.
pub struct FirstDeclaration;

impl LanguageHooks for FirstDeclaration {
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        if node.kind() != "program" {
            return false;
        }
        if let Some(first) = node.named_child(0) {
            ctx.visit_from_hook(first);
        }
        true
    }
}
