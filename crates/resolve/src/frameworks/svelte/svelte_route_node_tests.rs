// codechi:test zut
use super::svelte_route_node::svelte_route_node;
use ::shared::{Language, NodeKind};

#[test]
fn zut_svelte_route_node_stamps_the_given_time() {
    let node = svelte_route_node("src/routes/article/[slug]/+page.svelte", 1_234_567).unwrap();
    assert_eq!(node.updated_at, 1_234_567);
}

// Fork src/resolution/frameworks/svelte.ts:154-190,243-296.
#[test]
fn zut_page_node_has_the_route_identity_and_fields() {
    let result = svelte_route_node("src/routes/article/[slug]/+page.svelte", 0).unwrap();
    assert_eq!(result.id, "route:src/routes/article/[slug]/+page.svelte:/article/:slug:1");
    assert_eq!(result.kind, NodeKind::Route);
    assert_eq!(result.name, "/article/:slug");
    assert_eq!(result.qualified_name, "src/routes/article/[slug]/+page.svelte::route:/article/:slug");
    assert_eq!(result.file_path, "src/routes/article/[slug]/+page.svelte");
    assert_eq!(result.language, Language::Svelte);
    assert_eq!(result.start_line, 1);
    assert_eq!(result.end_line, 1);
    assert_eq!(result.start_column, 0);
    assert_eq!(result.end_column, 0);
    assert_eq!(result.docstring, None);
    assert_eq!(result.signature, None);
    assert_eq!(result.visibility, None);
    assert_eq!(result.is_exported, None);
    assert_eq!(result.is_async, None);
    assert_eq!(result.is_static, None);
    assert_eq!(result.is_abstract, None);
    assert_eq!(result.decorators, None);
    assert_eq!(result.type_parameters, None);
    assert_eq!(result.return_type, None);
}

// Fork src/resolution/frameworks/svelte.ts:154-190,266-296.
#[test]
fn zut_root_page_node_uses_root_route() {
    let result = svelte_route_node("src/routes/+page.svelte", 0).unwrap();
    assert_eq!(result.id, "route:src/routes/+page.svelte:/:1");
    assert_eq!(result.name, "/");
}

// Fork src/resolution/frameworks/svelte.ts:154-190,266-296.
#[test]
fn zut_backslash_file_spelling_is_preserved_in_the_node() {
    let result = svelte_route_node("src\\routes\\blog\\+page.svelte", 0).unwrap();
    assert_eq!(result.id, "route:src\\routes\\blog\\+page.svelte:/blog:1");
    assert_eq!(result.file_path, "src\\routes\\blog\\+page.svelte");
}

// Fork src/resolution/frameworks/svelte.ts:154-190,243-258.
#[test]
fn zut_non_page_route_files_and_pages_outside_routes_are_rejected() {
    for file in [
        "src/routes/x/+layout.svelte",
        "src/routes/x/+error.svelte",
        "src/routes/x/+page.ts",
        "src/routes/x/+page.js",
        "src/routes/x/+page.server.js",
        "src/routes/x/+server.ts",
        "src/routes/x/Page.svelte",
        "src/lib/+page.svelte",
    ] {
        assert!(svelte_route_node(file, 0).is_none(), "{file}");
    }
}
