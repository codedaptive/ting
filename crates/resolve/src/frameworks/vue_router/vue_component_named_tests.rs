// codechi:test rit
use super::vue_component_named::vue_component_named;
use ::resolve_base::{context::MemoryContext, test_support::node};
use ::shared::{Language, NodeKind};

// Fork vue-router.ts:340-349.
fn add(ctx: &mut MemoryContext, id: &str, file: &str) {
    ctx.add_node(node(id, NodeKind::Component, "View", "View", file, Language::Vue, 1));
}

#[test]
fn zut_ambiguous_name_chooses_the_one_candidate_under_app_root() {
    let mut ctx = MemoryContext::default();
    add(&mut ctx, "near", "apps/a/src/views/View.vue");
    add(&mut ctx, "far", "apps/b/src/views/View.vue");
    assert_eq!(vue_component_named("View", "apps/a/src/router/index.ts", &ctx).unwrap().id, "near");
}

#[test]
fn zut_ambiguous_name_with_no_candidate_under_app_root_is_none() {
    let mut ctx = MemoryContext::default();
    add(&mut ctx, "b", "apps/b/src/views/View.vue");
    add(&mut ctx, "c", "apps/c/src/views/View.vue");
    assert!(vue_component_named("View", "apps/a/src/router/index.ts", &ctx).is_none());
}

#[test]
fn zut_ambiguous_name_with_two_candidates_under_app_root_is_none() {
    let mut ctx = MemoryContext::default();
    add(&mut ctx, "one", "apps/a/src/views/View.vue");
    add(&mut ctx, "two", "apps/a/src/other/View.vue");
    assert!(vue_component_named("View", "apps/a/src/router/index.ts", &ctx).is_none());
}
