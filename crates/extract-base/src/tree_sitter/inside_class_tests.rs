// codechi:test zit
use super::{test_support::*, NodeExtra};
use ::shared::NodeKind;

#[test]
fn every_class_like_kind_but_not_an_enclosing_function_qualifies_as_a_member_owner() {
    with_context("fn f() {}", &Config::default(), |ctx, root| {
        for kind in [
            NodeKind::Class,
            NodeKind::Struct,
            NodeKind::Union,
            NodeKind::Interface,
            NodeKind::Trait,
            NodeKind::Enum,
            NodeKind::Module,
            NodeKind::EnumMember,
            NodeKind::Namespace,
            NodeKind::Function,
        ] {
            let index = ctx
                .create_node(
                    kind,
                    "owner",
                    root.named_child(0).unwrap(),
                    NodeExtra::default(),
                )
                .unwrap();
            ctx.push_scope(ctx.result.nodes[index].id.clone());
            assert_eq!(
                ctx.inside_class(),
                !matches!(kind, NodeKind::Namespace | NodeKind::Function),
                "{kind:?}"
            );
            ctx.pop_scope();
        }
    });
}
