// codechi:test zit
use super::super::{test_context::with_context, test_support::Config, NodeExtra};
use ::shared::NodeKind;
#[test]
fn zut_value_switch_disabled_capture_has_neither_target_nor_scope() {
    with_context("const TOKEN: u32 = 1;", &Config::default(), |ctx, root| {
        ctx.value_refs = false;
        ctx.capture_value_scope(NodeKind::Constant, "TOKEN", "constant:TOKEN", root);
        assert_eq!(ctx.dependencies.targets.len(), 0);
        assert_eq!(ctx.dependencies.scopes.len(), 0);
    });
}

#[test]
fn zut_value_switch_enabled_capture_has_target_and_scope() {
    with_context("const TOKEN: u32 = 1;", &Config::default(), |ctx, root| {
        ctx.value_refs = true;
        ctx.capture_value_scope(NodeKind::Constant, "TOKEN", "constant:TOKEN", root);
        assert_eq!(ctx.dependencies.targets.len(), 1);
        assert_eq!(ctx.dependencies.targets.get("TOKEN"), Some(&("constant:TOKEN".into(), 1)));
        assert_eq!(ctx.dependencies.scopes.len(), 1);
        assert_eq!(ctx.dependencies.scopes[0].name, "TOKEN");
    });
}

#[test]
fn zut_only_distinctive_file_values_become_targets_and_callables_become_readers() {
    with_context("fn reader() {}", &Config::default(), |ctx, root| {
        ctx.create_node(NodeKind::Variable, "TOKEN", root, NodeExtra::default());
        ctx.create_node(NodeKind::Variable, "low", root, NodeExtra::default());
        ctx.create_node(NodeKind::Function, "reader", root, NodeExtra::default());
        assert!(ctx.dependencies.targets.contains_key("TOKEN"));
        assert!(!ctx.dependencies.targets.contains_key("low"));
        assert_eq!(ctx.dependencies.scopes.len(), 3);
    });
}

// Fork 4fdda779 tree-sitter.ts:1348-1349 retains the exact createNode syntax node;
// the generic variable path passes its identifier child (4412), not the const_item parent.
#[test]
fn zut_an_identifier_reader_keeps_its_own_extent() {
    with_context("const LIMIT: u32 = OTHER;", &Config::default(), |ctx, root| {
        let name = root.named_child(0).unwrap().child_by_field_name("name").unwrap();
        ctx.create_node(NodeKind::Variable, "LIMIT", name, NodeExtra::default());
        let scope = ctx.dependencies.scopes.last().unwrap();
        assert_eq!(scope.range, ctx.layer.byte_range(name));
        assert_eq!(scope.kind, "identifier");
    });
}
