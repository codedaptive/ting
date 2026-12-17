// codechi:test zut
use super::astro_route_path::astro_route_path;

// Fork frameworks.test.ts:2068-2085; astro.ts:205-220.
#[test]
fn zut_converts_index_dynamic_rest_and_endpoint_paths() {
    for (input, expected) in [
        ("index.astro", "/"),
        ("blog/index.astro", "/blog"),
        ("about.astro", "/about"),
        ("blog/[slug].astro", "/blog/:slug"),
        ("[...path].astro", "/*path"),
        ("api/posts.ts", "/api/posts"),
        ("rss.xml.js", "/rss.xml"),
        ("tags/[tag]/[...page].astro", "/tags/:tag/*page"),
        ("posts/[...slug]/index.png.ts", "/posts/*slug/index.png"),
    ] {
        assert_eq!(astro_route_path(input), expected, "{input}");
    }
}
