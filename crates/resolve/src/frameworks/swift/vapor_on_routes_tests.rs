// codechi:test zut
use super::vapor_on_routes::vapor_on_routes;

#[test]
fn zut_regex_once_u1_on_multiline_unicode_and_method_decoy() {
    let source = "routes.on(.post, \"bad\", use: bad); éroutes.on(\n.POST, \"good\", use: show)";
    let found = vapor_on_routes("routes.swift", source, source, &Default::default(), &Default::default(), 0);
    assert_eq!(found.nodes.len(), 1);
    assert_eq!(found.nodes[0].name, "POST /good");
    assert_eq!(found.references.len(), 1);
    assert_eq!(found.references[0].reference_name, "@show");
}

#[test]
fn zut_on_routes_use_the_written_method_and_only_unlabeled_path_strings() {
    let source = "routes.on(.POST, \"import\", body: .collect(maxSize: \"1mb\"), use: importTodos)";
    let found = vapor_on_routes(
        "routes.swift",
        source,
        source,
        &Default::default(),
        &Default::default(),
        0,
    );
    assert_eq!(found.nodes.len(), 1);
    assert_eq!(found.nodes[0].name, "POST /import");
    assert_eq!(found.references[0].reference_name, "@importTodos");
}
