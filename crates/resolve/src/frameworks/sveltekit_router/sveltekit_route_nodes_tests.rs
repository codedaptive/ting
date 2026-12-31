// codechi:test rit
use super::{sveltekit_route_nodes::sveltekit_route_nodes, test_support::add_page};
use ::resolve_base::{context::MemoryContext, test_support::node};
use ::shared::{Language, NodeKind};

fn ids(ctx: &MemoryContext) -> Vec<String> {
    sveltekit_route_nodes(ctx).into_iter().map(|n| n.id).collect()
}

// Fork frameworks/sveltekit-router.ts:54-60: only `+page.svelte` routes the Svelte resolver named.
#[test]
fn zut_page_route_is_kept() {
    let mut ctx = MemoryContext::default();
    add_page(&mut ctx, "src/routes/a/+page.svelte", "/a");
    assert_eq!(ids(&ctx), ["route:src/routes/a/+page.svelte:/a:1"]);
}

// Fork frameworks/sveltekit-router.ts:57: a layout serves no screen.
#[test]
fn zut_layout_route_is_not_a_page() {
    let mut ctx = MemoryContext::default();
    add_page(&mut ctx, "src/routes/a/+layout.svelte", "/a");
    assert!(ids(&ctx).is_empty());
}

// Fork frameworks/sveltekit-router.ts:58: a route with another id shape is some other framework's.
#[test]
fn zut_route_with_another_id_is_not_kept() {
    let mut ctx = MemoryContext::default();
    let file = "src/routes/a/+page.svelte";
    ctx.add_file(file, "");
    ctx.add_node(node("route:GET /a", NodeKind::Route, "/a", "/a", file, Language::Svelte, 1));
    assert!(ids(&ctx).is_empty());
}

// Fork frameworks/sveltekit-router.ts:56.
#[test]
fn zut_route_in_another_language_is_not_kept() {
    let mut ctx = MemoryContext::default();
    let file = "src/routes/a/+page.svelte";
    ctx.add_file(file, "");
    ctx.add_node(node(&format!("route:{file}:/a:1"), NodeKind::Route, "/a", "/a", file, Language::Typescript, 1));
    assert!(ids(&ctx).is_empty());
}

// Fork frameworks/sveltekit-router.ts:66-68: the path must start with `/`.
#[test]
fn zut_route_without_leading_slash_is_not_kept() {
    let mut ctx = MemoryContext::default();
    add_page(&mut ctx, "src/routes/a/+page.svelte", "a");
    assert!(ids(&ctx).is_empty());
}
