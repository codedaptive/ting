// codechi:test rit
use super::route_component::route_component;
use ::resolve_base::{context::MemoryContext, test_support::node};
use ::shared::{Language, NodeKind};

// Fork vue-router.ts:356-399; __tests__/vue-router.test.ts:332-404.
#[test]
fn zut_lazy_index_import_finds_its_file_among_many_index_components() {
    let mut ctx = MemoryContext::default();
    for (id, file) in [("login", "src/views/login/index.vue"), ("other", "src/views/other/index.vue")] {
        ctx.add_file(file, "");
        ctx.add_node(node(id, NodeKind::Component, "index", "index", file, Language::Vue, 1));
    }
    let target = route_component("import:@/views/login/index#index", "src/router/index.ts", &ctx).unwrap();
    assert_eq!(target.id, "login");
}

#[test]
fn zut_index_name_does_not_fall_back_when_file_is_missing() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/views/other/index.vue", "");
    ctx.add_node(node("other", NodeKind::Component, "index", "index", "src/views/other/index.vue", Language::Vue, 1));
    assert!(route_component("import:@/views/missing/index#index", "src/router/index.ts", &ctx).is_none());
}

// Fork vue-router.ts:378-381 picks the first component in the resolved file, not the named component.
#[test]
fn zut_lazy_import_uses_first_component_in_file_even_if_the_second_is_named() {
    let mut ctx = MemoryContext::default();
    let file = "src/layouts.vue";
    ctx.add_file(file, "");
    ctx.add_node(node("first", NodeKind::Component, "OtherLayout", "OtherLayout", file, Language::Vue, 1));
    ctx.add_node(node("second", NodeKind::Component, "AdminLayout", "AdminLayout", file, Language::Vue, 2));
    assert_eq!(route_component("import:@/layouts.vue#AdminLayout", "src/router/index.ts", &ctx).unwrap().id, "first");
}
