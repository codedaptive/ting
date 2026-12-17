// codechi:test rit
use super::sveltekit_table_of::sveltekit_table_of;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

fn page(file: &str, path: &str) -> Node {
    node(&format!("route:{file}:{path}:1"), NodeKind::Route, path, path, file, Language::Svelte, 1)
}

// Fork frameworks/sveltekit-router.ts:88-91 with expo-router.ts:588-593: each app has its own table.
#[test]
fn zut_routes_are_split_by_app_root_in_first_seen_order() {
    let table = sveltekit_table_of(&[
        page("apps/web/src/routes/+page.svelte", "/"),
        page("src/routes/+page.svelte", "/"),
    ]);
    let roots: Vec<&str> = table.by_root.iter().map(|(root, _)| root).collect();
    assert_eq!(roots, ["apps/web/", ""]);
    assert_eq!(table.by_root.get("").unwrap().exact.get("/").unwrap().id, "route:src/routes/+page.svelte:/:1");
}

// Fork frameworks/sveltekit-router.ts:93-97: each trailing optional parameter can be left off.
#[test]
fn zut_two_trailing_optionals_serve_both_shorter_paths() {
    let table = sveltekit_table_of(&[page("src/routes/a/[[b]]/[[c]]/+page.svelte", "/a/:b?/:c?")]);
    let routes = table.by_root.get("").unwrap();
    let id = "route:src/routes/a/[[b]]/[[c]]/+page.svelte:/a/:b?/:c?:1";
    assert_eq!(routes.exact.get("/a/:b?").unwrap().id, id);
    assert_eq!(routes.exact.get("/a").unwrap().id, id);
}

// Fork frameworks/sveltekit-router.ts:99-102: a page serving the shortened path itself keeps it, whatever the order.
#[test]
fn zut_page_serving_the_shortened_path_keeps_it() {
    let table = sveltekit_table_of(&[
        page("src/routes/a/[[b]]/+page.svelte", "/a/:b?"),
        page("src/routes/a/+page.svelte", "/a"),
    ]);
    let routes = table.by_root.get("").unwrap();
    assert_eq!(routes.exact.get("/a").unwrap().id, "route:src/routes/a/+page.svelte:/a:1");
}
