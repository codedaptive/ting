// codechi:test zit
use super::{test_support::*, NodeExtra};
use ::shared::NodeKind;

#[test]
fn qualified_name_uses_parent_names_and_omits_the_file_and_parent_arity() {
    with_context("fn f() {}", &Config::default(), |ctx, root| {
        let syntax = root.named_child(0).unwrap();
        let parent = ctx
            .create_node(
                NodeKind::Function,
                "outer",
                syntax,
                NodeExtra {
                    qualified_name: Some("outer/1".into()),
                    ..Default::default()
                },
            )
            .unwrap();
        ctx.push_scope(ctx.result.nodes[parent].id.clone());
        let child = ctx
            .create_node(NodeKind::Function, "inner", syntax, NodeExtra::default())
            .unwrap();
        assert_eq!(ctx.result.nodes[child].qualified_name, "outer::inner");
        assert_eq!(
            ctx.result.edges.last().unwrap().source,
            ctx.result.nodes[parent].id
        );
    });
}
