use super::{extract_tree_sitter, ExtractorContext, LanguageHooks, Node, NodeKind, Ts};
use extract_base_context::NodeExtra;
use shared::{EdgeKind, ReferenceKind};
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
            &Ts(Box::new(Consume { walk })),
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

struct HandleOuter;
impl LanguageHooks for HandleOuter {
    fn extract_call(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        ctx.walk_source().node_text(node).starts_with("outer(")
    }
}

#[test]
fn a_handled_call_still_visits_the_arguments() {
    let result = extract_tree_sitter("test.ts", "function run() { outer(inner()); }", &Ts(Box::new(HandleOuter)));
    let calls: Vec<_> = result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls))
        .map(|r| r.reference_name.as_str())
        .collect();
    assert_eq!(calls, ["inner"]);
}
