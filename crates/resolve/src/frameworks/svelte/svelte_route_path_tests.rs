// codechi:test zut
use super::svelte_route_path::svelte_route_path;

// Fork src/resolution/frameworks/svelte.ts:266-296.
#[test]
fn root_and_nested_static_routes() {
    for (file, expected) in [
        ("src/routes/+page.svelte", "/"),
        ("a/routes/b/routes/c/+page.svelte", "/b/routes/c"),
    ] {
        assert_eq!(svelte_route_path(file).as_deref(), Some(expected), "{file}");
    }
}

// Fork src/resolution/frameworks/svelte.ts:266-296.
#[test]
fn dynamic_and_embedded_parameters() {
    for (file, expected) in [
        ("src/routes/article/[slug]/+page.svelte", "/article/:slug"),
        ("src/routes/profile/@[user]/favorites/+page.svelte", "/profile/@:user/favorites"),
        ("src/routes/[[lang]]/about/+page.svelte", "/:lang?/about"),
        ("src/routes/files/[...rest]/+page.svelte", "/files/*rest"),
    ] {
        assert_eq!(svelte_route_path(file).as_deref(), Some(expected), "{file}");
    }
}

// Fork src/resolution/frameworks/svelte.ts:266-296.
#[test]
fn route_groups_are_omitted() {
    for (file, expected) in [
        ("src/routes/(app)/(layout)/blocks/+page.svelte", "/blocks"),
        ("src/routes/(app)/+page.svelte", "/"),
    ] {
        assert_eq!(svelte_route_path(file).as_deref(), Some(expected), "{file}");
    }
}

// Fork src/resolution/frameworks/svelte.ts:266-296.
#[test]
fn parameter_matchers_are_stripped() {
    for (file, expected) in [
        ("src/routes/items/[id=int]/+page.svelte", "/items/:id"),
        ("src/routes/[[lang=locale]]/+page.svelte", "/:lang?"),
        ("src/routes/files/[...path=file]/+page.svelte", "/files/*path"),
    ] {
        assert_eq!(svelte_route_path(file).as_deref(), Some(expected), "{file}");
    }
}

// Fork src/resolution/frameworks/svelte.ts:266-296.
#[test]
fn backslashes_are_normalized() {
    assert_eq!(svelte_route_path("src\\routes\\blog\\[slug]\\+page.svelte").as_deref(), Some("/blog/:slug"));
}

// Fork src/resolution/frameworks/svelte.ts:266-296.
#[test]
fn paths_without_a_routes_segment_are_rejected() {
    for file in ["routes/+page.svelte", "src/lib/+page.svelte"] {
        assert_eq!(svelte_route_path(file), None, "{file}");
    }
}
