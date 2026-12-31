// codechi:test rit
use super::is_name_pick_eligible::is_name_pick_eligible;
use super::test_support::reference;
use super::test_support::target;
use ::resolve_base::context::MemoryContext;
use ::shared::EdgeKind;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use ::shared::Visibility;

const OTHER: &str = "App/Models/Nested.swift";

fn nested_under(owner_kind: NodeKind, file: &str) -> (MemoryContext, ::shared::Node) {
    let mut ctx = MemoryContext::default();
    let mut nested = target("Account", NodeKind::Struct, file);
    nested.qualified_name = "Owner::Account".into();
    ctx.add_node(target("Owner", owner_kind, file));
    ctx.add_node(nested.clone());
    (ctx, nested)
}

#[test]
fn an_inheritance_ref_never_names_its_own_node() {
    let mut ctx = MemoryContext::default();
    let own = target("Account", NodeKind::Struct, "App/Caller.swift");
    ctx.add_node(own.clone());
    let mut r = reference("Account");
    r.from_node_id = own.id.clone();
    r.reference_kind = ReferenceKind::Edge(EdgeKind::Extends);
    assert!(!is_name_pick_eligible(&own, &r, &ctx));
    r.reference_kind = ReferenceKind::Edge(EdgeKind::Implements);
    assert!(!is_name_pick_eligible(&own, &r, &ctx));
    r.reference_kind = ReferenceKind::Edge(EdgeKind::References);
    assert!(is_name_pick_eligible(&own, &r, &ctx));
}

#[test]
fn a_type_declared_inside_another_files_function_is_out_of_reach() {
    let mut ctx = MemoryContext::default();
    let mut body = target("make", NodeKind::Function, OTHER);
    body.end_line = 50;
    let mut local = target("Account", NodeKind::Struct, OTHER);
    local.qualified_name = "make::Account".into();
    local.start_line = 5;
    local.end_line = 15;
    ctx.add_node(body);
    ctx.add_node(local.clone());
    assert!(!is_name_pick_eligible(&local, &reference("Account"), &ctx));
}

#[test]
fn a_nested_type_is_eligible_in_its_own_file() {
    let (ctx, nested) = nested_under(NodeKind::Class, "App/Caller.swift");
    assert!(is_name_pick_eligible(&nested, &reference("Account"), &ctx));
}

#[test]
fn a_type_nested_in_any_owner_type_of_another_file_is_not_a_bare_name() {
    for owner in [
        NodeKind::Class,
        NodeKind::Struct,
        NodeKind::Interface,
        NodeKind::Enum,
        NodeKind::Trait,
        NodeKind::Protocol,
    ] {
        let (ctx, nested) = nested_under(owner, OTHER);
        assert!(
            !is_name_pick_eligible(&nested, &reference("Account"), &ctx),
            "{owner:?} owner"
        );
    }
}

#[test]
fn a_top_level_type_of_another_file_is_eligible_only_when_visible_across_files() {
    let mut ctx = MemoryContext::default();
    let mut top = target("Account", NodeKind::Struct, OTHER);
    ctx.add_node(top.clone());
    assert!(is_name_pick_eligible(&top, &reference("Account"), &ctx));
    top.visibility = Some(Visibility::Private);
    assert!(!is_name_pick_eligible(&top, &reference("Account"), &ctx));
}

#[test]
fn an_owner_that_is_not_a_type_kind_does_not_make_it_nested() {
    let (ctx, under_namespace) = nested_under(NodeKind::Namespace, OTHER);
    assert!(is_name_pick_eligible(&under_namespace, &reference("Account"), &ctx));
}
