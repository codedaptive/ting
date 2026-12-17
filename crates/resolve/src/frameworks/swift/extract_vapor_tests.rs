// codechi:test zut
use super::extract_vapor::extract_vapor;

#[test]
fn zut_every_node_carries_the_given_time() {
    let source = "app.get(\"closure\") { invoke() }\napp.on(.POST, \"on\", use: onHandler)\napp.get(\"use\", use: useHandler)";
    let found = extract_vapor("routes.swift", source, 1_234_567);
    assert!(found.nodes.len() >= 2);
    assert!(found.nodes.iter().all(|node| node.updated_at == 1_234_567));
}

#[test]
fn zut_extraction_blanks_comments_preserves_original_widths_and_keeps_pass_order() {
    let source = "app.get(\"closure\") { invoke() }\napp.on(.POST, \"on\", use: onHandler)\napp.get(\"🙂\", /* 🦀 */ use: useHandler)\n// app.get(\"fake\", use: fake)\n";
    let found = extract_vapor("routes.swift", source, 0);
    assert_eq!(
        found
            .nodes
            .iter()
            .map(|node| node.name.as_str())
            .collect::<Vec<_>>(),
        ["GET /🙂", "POST /on", "GET /closure"]
    );
    let original_match = "app.get(\"🙂\", /* 🦀 */ use: useHandler";
    assert_eq!(
        found.nodes[0].end_column,
        u32::try_from(original_match.encode_utf16().count()).unwrap()
    );
    assert_eq!(
        found
            .references
            .iter()
            .map(|r| r.reference_name.as_str())
            .collect::<Vec<_>>(),
        ["@useHandler", "@onHandler", "invoke"]
    );
    assert!(extract_vapor("routes.ts", source, 0).nodes.is_empty());
}
