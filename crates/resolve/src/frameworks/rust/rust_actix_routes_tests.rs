// codechi:test zut
use super::rust_actix_routes::rust_actix_routes;

#[test]
fn zut_resource_chain_stops_at_its_enclosing_call_and_next_resource() {
    let text = ".service(web::resource(\"/a\").to(api::a)).route(\"/b\", web::post().to(b))\nweb::resource(\"/c\").route(web::get().to(c))";
    let found = rust_actix_routes("a.rs", text, text, 0);
    assert_eq!(found.nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["ANY /a", "GET /c", "POST /b"]);
    assert_eq!(found.references.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["a", "c", "b"]);
}

#[test]
fn zut_resources_and_direct_routes_keep_multiline_whitespace_and_literal_dots() {
    let text = "web::resource(\"/a\")\n.to(one)\n.service(web::resource(\"/b\").route(web::post() .to(two)))\nXroute(\"/bad\", web::get().to(no)) .route(\"/c\",\n web::get().to(three))";
    let found = rust_actix_routes("a.rs", text, text, 0);
    assert_eq!(found.nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["ANY /a", "POST /b", "GET /c"]);
    assert_eq!(found.references.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["one", "two", "three"]);
}
