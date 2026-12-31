// codechi:test zit
use super::{sveltekit_table, test_support::add_page};
use ::resolve_base::context::MemoryContext;

// Fork frameworks/sveltekit-router.ts:53-86.
#[test]
fn zut_rest_route_is_excluded() {
    let mut ctx = MemoryContext::default();
    add_page(&mut ctx, "src/routes/a/[...rest]/+page.svelte", "/a/*rest");
    let table = sveltekit_table(&ctx);
    assert!(table.by_root.values().all(|routes| routes.exact.is_empty()));
}

// Fork frameworks/sveltekit-router.ts:88-102.
#[test]
fn zut_trailing_optional_route_also_serves_shortened_address() {
    let mut ctx = MemoryContext::default();
    add_page(&mut ctx, "src/routes/a/[[b]]/+page.svelte", "/a/:b?");
    let table = sveltekit_table(&ctx);
    let routes = table.by_root.get("").unwrap();
    assert_eq!(routes.exact.get("/a").unwrap().id, "route:src/routes/a/[[b]]/+page.svelte:/a/:b?:1");
}
