// codechi:test rit
use super::local_search_start::local_search_start;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

// Fork frameworks/sveltekit-router.ts:159-160 and vue-router.ts:531-532.
fn call_at(line: u32) -> ::resolve_base::types::UnresolvedRef {
    uref("caller", "goto", ReferenceKind::Edge(EdgeKind::Calls), "src/a.ts", Language::Typescript, line)
}

#[test]
fn zut_enclosing_node_in_the_same_file_starts_the_search() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("caller", NodeKind::Function, "f", "f", "src/a.ts", Language::Typescript, 7));
    assert_eq!(local_search_start(&ctx, &call_at(90)), 7);
}

#[test]
fn zut_enclosing_node_in_another_file_falls_back_to_forty_lines_above() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("caller", NodeKind::Function, "f", "f", "src/b.ts", Language::Typescript, 7));
    assert_eq!(local_search_start(&ctx, &call_at(90)), 50);
}

#[test]
fn zut_no_enclosing_node_is_forty_lines_above_floored_at_one() {
    let ctx = MemoryContext::default();
    assert_eq!(local_search_start(&ctx, &call_at(41)), 1);
    assert_eq!(local_search_start(&ctx, &call_at(2)), 1);
    assert_eq!(local_search_start(&ctx, &call_at(42)), 2);
}
