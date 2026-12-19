use std::collections::BTreeSet;

use super::{assert_layer_matches_full, layer_extra_reach, layer_synthesis, Fixture, LayerHeld};
use ::resolve_base::test_support::node;
use ::shared::{EdgeKind, Language, NodeKind};

fn assert_rebuilt(mut graph: Fixture, held: &str, from: &str, to: &str, kind: EdgeKind, pass: &str) {
    graph.connect(from, to, kind);
    graph.edges.last_mut().unwrap().metadata = Some(serde_json::Map::from_iter([
        ("synthesizedBy".into(), pass.into()),
    ]));
    let result = layer_synthesis(&graph, &graph.ctx, &[held.to_owned()].into(), &BTreeSet::new());
    let edges: Vec<_> = result.edges.iter().map(|e| (e.source.as_str(), e.target.as_str(), e.kind)).collect();
    assert_eq!(edges, [(from, to, kind)], "{pass}");
    assert_layer_matches_full(&graph, &[held]);
}

#[test]
fn unheld_test_requests_held_route() {
    let mut graph = Fixture::default();
    let test = "tests/Feature/SongTest.php";
    let api = "routes/api.php";
    let route = "GET /api/songs";
    graph.ctx.add_file(test, "$this->getJson('api/songs');");
    graph.ctx.add_file(api, "");
    graph.ctx.add_node(node("test", NodeKind::File, test, test, test, Language::Php, 1));
    graph.ctx.add_node(node("songs", NodeKind::Route, route, route, api, Language::Php, 1));
    assert_rebuilt(graph, api, "test", "songs", EdgeKind::Calls, "test-request");
}

#[test]
fn unheld_menu_links_held_page() {
    let mut graph = Fixture::default();
    let menu = "src/lib/Menu.svelte";
    let page = "src/routes/login/+page.svelte";
    let route = "route:src/routes/login/+page.svelte:/login:1";
    graph.ctx.add_file(menu, "<a href='/login'>");
    graph.ctx.add_file(page, "");
    graph.ctx.add_node(node("menu", NodeKind::Component, "Menu", "Menu", menu, Language::Svelte, 1));
    graph.ctx.add_node(node(route, NodeKind::Route, "/login", "/login", page, Language::Svelte, 1));
    assert_rebuilt(graph, page, "menu", route, EdgeKind::Navigates, "sveltekit-link");
}

#[test]
fn unheld_parent_renders_held_bare_tag() {
    let mut graph = Fixture::default();
    for (name, path, text) in [
        ("Parent", "parent.jsx", "function Parent() { return <Child />; }"),
        ("Child", "child.jsx", "function Child() {}"),
    ] {
        graph.ctx.add_file(path, text);
        graph.ctx.add_node(node(name, NodeKind::Function, name, name, path, Language::Jsx, 1));
    }
    assert_rebuilt(graph, "child.jsx", "Parent", "Child", EdgeKind::Calls, "jsx-render");
}

#[test]
fn held_go_owner_contains_unheld_method() {
    let mut graph = Fixture::default();
    graph.ctx.add_file("owner.go", "type T struct {}");
    graph.ctx.add_file("method.go", "func (t T) M() {}");
    graph.ctx.add_node(node("T", NodeKind::Struct, "T", "T", "owner.go", Language::Go, 1));
    graph.ctx.add_node(node("M", NodeKind::Method, "M", "T::M", "method.go", Language::Go, 1));
    assert_rebuilt(graph, "owner.go", "T", "M", EdgeKind::Contains, "go-method-contains");
}

#[test]
fn changed_mapper_breaks_unique_match_but_unrelated_change_preserves_it() {
    let mut graph = Fixture::default();
    let held = ["m.xml".to_owned()].into();
    graph.ctx.add_file("m.xml", "");
    graph.ctx.add_file("M.java", "interface M { int get(); }");
    graph.ctx.add_file("other.ts", "run()");
    graph.ctx.add_node(node("xml", NodeKind::Method, "get", "pkg.M::get", "m.xml", Language::Xml, 1));
    graph.ctx.add_node(node("java", NodeKind::Method, "get", "pkg::M::get", "M.java", Language::Java, 1));
    let initial = layer_synthesis(&graph, &graph.ctx, &held, &BTreeSet::new());
    assert_eq!(initial.edges.len(), 1);
    assert_eq!(initial.edges[0].source, "java");
    assert_eq!(initial.edges[0].target, "xml");
    let unrelated = ["other.ts".to_owned()].into();
    assert_eq!(layer_synthesis(&graph, &graph.ctx, &held, &unrelated).edges, initial.edges);
    graph.ctx.add_file("M.java", "interface M { int get(); int get(int id); }");
    graph.ctx.add_node(node("second", NodeKind::Method, "get", "pkg::M::get", "M.java", Language::Java, 2));
    let changed = ["M.java".to_owned(), "m.xml".to_owned(), "gone.java".to_owned()].into();
    let extra = layer_extra_reach(&graph, &graph.ctx, &LayerHeld::new(&graph.ctx, &held), &changed);
    assert_eq!(extra.files, ["M.java"]);
    assert_eq!(extra.nodes.len(), 2);
    assert!(layer_synthesis(&graph, &graph.ctx, &held, &changed).edges.is_empty());
    assert_layer_matches_full(&graph, &["m.xml"]);
}

#[test]
fn base_changed_unheld_method_is_the_only_route_to_contains() {
    let mut graph = Fixture::default();
    graph.ctx.add_file("owner.go", "type T struct {}");
    graph.ctx.add_file("method.go", "func (t T) M() {}");
    graph.ctx.add_node(node("T", NodeKind::Struct, "T", "T", "owner.go", Language::Go, 1));
    graph.ctx.add_node(node("M", NodeKind::Method, "M", "T::M", "method.go", Language::Go, 1));
    let held = ["owner.go".to_owned()].into();
    for (changed, expected) in [
        (BTreeSet::from(["method.go".to_owned()]), vec![("T", "M", EdgeKind::Contains)]),
        (BTreeSet::new(), vec![]),
    ] {
        let result = layer_synthesis(&graph, &graph.ctx, &held, &changed);
        let edges: Vec<_> = result.edges.iter().map(|e| (e.source.as_str(), e.target.as_str(), e.kind)).collect();
        assert_eq!(edges, expected, "{changed:?}");
    }
}
