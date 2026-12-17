// codechi:test zut
use super::extract_rust::extract_rust;

#[test]
fn zut_every_node_carries_the_given_time() {
    let source = "#[post(\"/attribute\")]\nfn create() {}\n.route(\"/axum\", get(list));\nweb::resource(\"/actix\").to(show)";
    let found = extract_rust("a.rs", source, 1_234_567);
    assert!(found.nodes.len() >= 2);
    assert!(found.nodes.iter().all(|node| node.updated_at == 1_234_567));
}

#[test]
fn zut_extension_guard_comments_and_pass_order() {
    let text = "// #[get(\"/comment\")]\n.route(\"/axum\", get(list));\n#[post(\"/attribute\")]\nfn create() {}\nweb::resource(\"/actix\").to(show)";
    assert!(extract_rust("a.txt", text, 0).nodes.is_empty());
    let found = extract_rust("a.rs", text, 0);
    assert_eq!(found.nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["POST /attribute", "GET /axum", "ANY /actix"]);
    assert_eq!(found.references.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["create", "list", "show"]);
}
