// codechi:test zut
use super::vapor_closure_routes::vapor_closure_routes;

#[test]
fn zut_closure_routes_own_their_calls_and_an_unbalanced_body_has_none() {
    let source = "try await app.get(\"hello\") { req in Greeter.audit(req) }\napp.webSocket(\"chat\") { req, ws in ws.send(\"hi\") }\nroutes.on(.POST, \"x\") { req in accept(req) }\napp.get(\"open\") { dangling()";
    let found = vapor_closure_routes("routes.swift", source, source, &Default::default(), 0);
    assert_eq!(
        found
            .nodes
            .iter()
            .map(|node| node.name.as_str())
            .collect::<Vec<_>>(),
        ["GET /hello", "WS /chat", "POST /x", "GET /open"]
    );
    assert_eq!(
        found
            .references
            .iter()
            .map(|r| r.reference_name.as_str())
            .collect::<Vec<_>>(),
        ["Greeter.audit", "ws.send", "accept"]
    );
}

#[test]
fn zut_conditional_bodies_client_requests_and_use_handlers_are_not_closure_routes() {
    let source = "if let owner = req.parameters.get(\"owner\") { fake() }\nreq.client.get(\"https://example.com\") { fake() }\nclient.get(\"local\") { fake() }\napp.get(\"x\", use: handler) { fake() }";
    assert!(
        vapor_closure_routes("routes.swift", source, source, &Default::default(), 0)
            .nodes
            .is_empty()
    );
}

#[test]
fn zut_on_routes_and_ascii_use_boundary_apply_across_lines() {
    let source = "app.on(.POST,\n \"café\") { save() }\napp.get(\"ok\", reuse: handler) { save() }\napp.get(\"bad\", éuse: handler) { save() }";
    let found = vapor_closure_routes("routes.swift", source, source, &Default::default(), 0);
    assert_eq!(found.nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["POST /café", "GET /ok"]);
}
