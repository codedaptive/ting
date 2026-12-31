// codechi:test zut
use super::rust_axum_routes::rust_axum_routes;

#[test]
fn zut_only_top_level_handlers_are_routes_and_unbalanced_calls_are_ignored() {
    let text = ".route(\"/x\", get(|| async { cache.get(key) }).post(api::save))\n.route(\"/bad\", get(lost)";
    let found = rust_axum_routes("a.rs", text, text, 0);
    assert_eq!(found.nodes.len(), 1);
    assert_eq!(found.nodes[0].name, "POST /x");
    assert_eq!(found.references[0].reference_name, "save");
    assert_eq!(found.references[0].column, u32::try_from(text.find("save").unwrap()).unwrap());
}

#[test]
fn zut_route_methods_use_ascii_boundaries_and_multiline_whitespace() {
    let text = ".route(\"/x\", forget(bad).éget(good).\n post(save))";
    let found = rust_axum_routes("a.rs", text, text, 0);
    assert_eq!(found.nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["GET /x", "POST /x"]);
    assert_eq!(found.references.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["good", "save"]);
}
