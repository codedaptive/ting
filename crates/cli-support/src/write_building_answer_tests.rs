// codechi:test zut
use super::write_building_answer;
use serde_json::json;
use std::path::Path;

#[test]
fn building_answer_writes_one_line_and_returns_the_format_exit_code() {
    let note = "Ting is building the index for /root. It is not ready yet; use your built-in tools \
                (Read/Grep/Glob) for this codebase meanwhile, and retry Ting here later; a large \
                repository takes minutes to build.";
    let queued = format!("{note} Its build is queued: 0 jobs wait ahead of it.");
    let building = json!({"indexBuild": "building", "root": "/root", "message": note});
    let queued_object = json!({"indexBuild": "queued", "root": "/root", "queuePlace": 0, "message": queued});
    for (place, json, expected, code) in [
        (None, false, format!("{note}\n"), 0),
        (Some(0), false, format!("{queued}\n"), 0),
        (None, true, format!("{building}\n"), 75),
        (Some(0), true, format!("{queued_object}\n"), 75),
    ] {
        let mut out = Vec::new();
        assert_eq!(write_building_answer(Path::new("/root"), place, json, &mut out).unwrap(), code, "{place:?} {json}");
        assert_eq!(String::from_utf8(out).unwrap(), expected, "{place:?} {json}");
    }
}
