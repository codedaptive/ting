// codechi:test zut
use super::building_json::building_json;
use serde_json::{json, Value};
use std::path::Path;

#[test]
fn building_json_is_the_one_building_object_for_the_root() {
    let root = Path::new("/root with \"quotes\"");
    let parsed: Value = serde_json::from_str(&building_json(root)).unwrap();
    assert_eq!(parsed, json!({
        "indexBuild": "building",
        "root": "/root with \"quotes\"",
        "message": "Ting is building the index for /root with \"quotes\". It is not ready yet; use your built-in tools (Read/Grep/Glob) for this codebase meanwhile, and retry Ting here later; a large repository takes minutes to build.",
    }));
}
