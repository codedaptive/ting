// codechi:test zit
use super::{test_support::*, NodeExtra};
use ::shared::NodeKind;

#[test]
fn leaving_a_scope_restores_the_parent_for_the_next_declaration() {
    with_context("fn f() {}", &Config::default(), |ctx, root| {
        ctx.push_scope("synthetic".into());
        ctx.pop_scope();
        let index = ctx
            .create_node(
                NodeKind::Function,
                "next",
                root.named_child(0).unwrap(),
                NodeExtra::default(),
            )
            .unwrap();
        assert_eq!(ctx.result.edges.last().unwrap().source, "file:src/test.rs");
        assert_eq!(ctx.result.nodes[index].qualified_name, "next");
    });
}
