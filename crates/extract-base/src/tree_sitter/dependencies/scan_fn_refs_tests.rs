// codechi:test rit
use super::super::{
    callable_test_support::CallableFixture, extract_tree_sitter, ExtractorContext, LanguageHooks,
    NodeExtra,
};
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use ::tree_sitter::Node;
struct Consume {
    walk: bool,
}
impl LanguageHooks for Consume {
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        if node.kind() != "lexical_declaration" {
            return false;
        }
        if self.walk {
            let declarator = node.named_child(0).unwrap();
            let index = ctx
                .create_node(NodeKind::Constant, "cfg", declarator, NodeExtra::default())
                .unwrap();
            ctx.push_scope(ctx.result.nodes[index].id.clone());
            ctx.walk_initializer(declarator.child_by_field_name("value").unwrap(), "");
            ctx.pop_scope();
        }
        true
    }
}
#[test]
fn consumed_subtrees_capture_forward_callbacks_and_skip_initializers_the_hook_already_walked() {
    for walk in [false, true] {
        let result = extract_tree_sitter(
            "test.ts",
            "const cfg = register(callback); function callback() {}",
            &CallableFixture {
                hooks: Box::new(Consume { walk }),
                ..Default::default()
            },
        );
        let refs: Vec<_> = result
            .unresolved_references
            .iter()
            .filter(|r| r.reference_kind == ReferenceKind::FunctionRef)
            .collect();
        assert_eq!(refs.len(), 1);
        let owner = if walk {
            result.nodes.iter().find(|n| n.name == "cfg").unwrap()
        } else {
            &result.nodes[0]
        };
        assert_eq!(refs[0].from_node_id, owner.id);
        assert_eq!(refs[0].reference_name, "callback");
    }
}
