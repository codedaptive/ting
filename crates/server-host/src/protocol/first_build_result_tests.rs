// codechi:test zut
use super::first_build_result::first_build_result;
use serde_json::json;
use std::path::Path;

#[test]
fn zut_first_build_result_marks_the_build_for_the_cli() {
    let note = "Ting is building the index for /repo. It is not ready yet; use your built-in tools (Read/Grep/Glob) for this codebase meanwhile, and retry Ting here later; a large repository takes minutes to build.";
    let queued = format!("{note} Its build is queued: 2 jobs wait ahead of it.");
    for (place, expected) in [
        (None, json!({"content": [{"type": "text", "text": note}], "indexBuild": "building", "indexRoot": "/repo", "rebuildInProgress": false})),
        (Some(2), json!({"content": [{"type": "text", "text": queued}], "indexBuild": "queued", "queuePlace": 2, "indexRoot": "/repo", "rebuildInProgress": false})),
    ] {
        assert_eq!(first_build_result(Path::new("/repo"), place).unwrap(), expected, "{place:?}");
    }
}
