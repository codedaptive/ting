// codechi:test rit
use super::{cached_sveltekit_table::cached_sveltekit_table, test_support::add_page, SveltekitRouterFramework};
use crate::frameworks::FrameworkResolver;
use ::resolve_base::context::MemoryContext;

fn served_paths(framework: &SveltekitRouterFramework, ctx: &MemoryContext) -> Vec<String> {
    let cache = cached_sveltekit_table(framework, ctx);
    cache.1.by_root.values().flat_map(|routes| routes.exact.iter().map(|(path, _)| path.to_string())).collect()
}

// Fork frameworks/sveltekit-router.ts:77-80: the table follows the routes of the context asked.
#[test]
fn zut_table_is_rebuilt_when_the_routes_change() {
    let framework = SveltekitRouterFramework::default();
    let mut first = MemoryContext::default();
    add_page(&mut first, "src/routes/a/+page.svelte", "/a");
    assert_eq!(served_paths(&framework, &first), ["/a"]);
    let mut second = MemoryContext::default();
    add_page(&mut second, "src/routes/b/+page.svelte", "/b");
    assert_eq!(served_paths(&framework, &second), ["/b"]);
}

#[test]
fn zut_clear_caches_empties_the_cached_table() {
    let framework = SveltekitRouterFramework::default();
    let mut ctx = MemoryContext::default();
    add_page(&mut ctx, "src/routes/a/+page.svelte", "/a");
    drop(cached_sveltekit_table(&framework, &ctx));
    framework.clear_caches();
    let cache = framework.table_cache.lock().unwrap();
    assert!(cache.0.is_empty());
    assert!(cache.1.by_root.is_empty());
}
