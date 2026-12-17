// codechi:test zit
use super::VaporFramework;
use crate::frameworks::FrameworkResolver;

mod integration {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn zit_extract_stamps_every_node_with_the_same_clock_time() {
        let source = "app.get(\"closure\") { invoke() }\napp.on(.POST, \"on\", use: onHandler)\napp.get(\"use\", use: useHandler)";
        let before = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
        let result = VaporFramework.extract("routes.swift", source);
        let after = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
        assert!(result.nodes.len() >= 2);
        let timestamp = result.nodes[0].updated_at;
        assert!((before..=after).contains(&timestamp));
        assert!(result.nodes.iter().all(|node| node.updated_at == timestamp));
    }
}

#[test]
fn zut_regex_once_u1_claims_entire_input_not_a_line_or_partial_name() {
    for name in ["A.B@go\n", "prefix A.B@go", "A.B@go suffix", "A.B@go\nC@run"] {
        assert!(!VaporFramework.claims_reference(name), "{name:?}");
    }
    assert!(VaporFramework.claims_reference("_A.B2@go_2"));
}

#[test]
fn zut_only_ascii_encoded_handlers_are_claimed() {
    for name in ["@index", "Type@method", "API.Type@method"] {
        assert!(VaporFramework.claims_reference(name), "{name}");
    }
    for name in [
        "index",
        "Type.method",
        "Type@",
        "Åpi@method",
        "Type@méthod",
        "API..Type@method",
    ] {
        assert!(!VaporFramework.claims_reference(name), "{name}");
    }
}
