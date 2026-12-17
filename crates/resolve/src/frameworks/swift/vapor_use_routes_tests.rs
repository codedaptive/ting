// codechi:test zut
use super::vapor_use_routes::vapor_use_routes;

#[test]
fn zut_regex_once_u1_use_method_boundary_and_unicode_receiver() {
    let source = "routes.getter(\"bad\", use: bad); éroutes.get(\n\"good\", use: show)";
    let found = vapor_use_routes("routes.swift", source, source, &Default::default(), &Default::default(), 0);
    assert_eq!(found.nodes.len(), 1);
    assert_eq!(found.nodes[0].name, "GET /good");
    assert_eq!(found.references.len(), 1);
    assert_eq!(found.references[0].reference_name, "@show");
}

#[test]
fn zut_use_routes_accept_multiline_non_string_arguments_but_require_the_comma_before_use() {
    let source = "app.get(\n \"users\", User.parameter, \"edit\", use: UserController.edit)\nreq.get(foo.use: bar)\n";
    let found = vapor_use_routes(
        "routes.swift",
        source,
        source,
        &Default::default(),
        &Default::default(),
        0,
    );
    assert_eq!(found.nodes.len(), 1);
    assert_eq!(found.nodes[0].name, "GET /users/edit");
    assert_eq!(found.references[0].reference_name, "UserController@edit");
    assert_eq!(found.nodes[0].start_line, 1);
}
