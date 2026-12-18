// codechi:test zut
use super::building_json::building_json;
use serde_json::{json, Value};
use std::path::Path;

#[test]
fn building_json_is_the_one_building_object_for_the_root() {
    let root = Path::new("/root with \"quotes\"");
    let note = "Ting is building the index for /root with \"quotes\". It is not ready yet; use your built-in tools (Read/Grep/Glob) for this codebase meanwhile, and retry Ting here later; a large repository takes minutes to build.";
    for (queue_place, expected) in [
        (None, json!({"indexBuild": "building", "root": "/root with \"quotes\"", "message": note})),
        (Some(3), json!({
            "indexBuild": "queued",
            "root": "/root with \"quotes\"",
            "queuePlace": 3,
            "message": format!("{note} Its build is queued: 3 jobs wait ahead of it."),
        })),
    ] {
        let parsed: Value = serde_json::from_str(&building_json(root, queue_place)).unwrap();
        assert_eq!(parsed, expected, "{queue_place:?}");
    }
}
