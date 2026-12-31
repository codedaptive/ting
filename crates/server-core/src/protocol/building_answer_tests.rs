// codechi:test zut
use super::building_answer::building_answer;
use super::QueuedPlace;
use serde_json::{json, Value};
use std::path::Path;

#[test]
fn zut_building_answer_is_the_note_or_one_index_build_object() {
    let root = Path::new("/root with \"quotes\"");
    let note = "Ting is building the index for /root with \"quotes\". It is not ready yet; use your built-in tools (Read/Grep/Glob) for this codebase meanwhile, and retry Ting here later; a large repository takes minutes to build.";
    let queued = format!("{note} Its build is queued: 3 jobs wait ahead of it.");
    let cold = format!("{note} Its build is queued: 3 jobs wait ahead of it, and 1 cold build waits for a build slot ahead of it.");
    let local = Some(QueuedPlace { jobs_ahead: 3, cold_builds_ahead: 0 });
    let waiting = Some(QueuedPlace { jobs_ahead: 3, cold_builds_ahead: 1 });
    for (place, json, expected, code) in [
        (None, false, Value::String(note.into()), 0),
        (local, false, Value::String(queued.clone()), 0),
        (waiting, false, Value::String(cold.clone()), 0),
        (None, true, json!({"indexBuild": "building", "root": "/root with \"quotes\"", "message": note}), 75),
        (local, true, json!({"indexBuild": "queued", "root": "/root with \"quotes\"", "queuePlace": 3, "message": queued}), 75),
        (waiting, true, json!({"indexBuild": "queued", "root": "/root with \"quotes\"", "queuePlace": 3, "message": cold}), 75),
    ] {
        let (line, exit) = building_answer(root, place, json);
        let got = if json { serde_json::from_str(&line).unwrap() } else { Value::String(line.clone()) };
        assert!(!line.contains('\n'), "{place:?} {json}");
        assert_eq!((got, exit), (expected, code), "{place:?} {json}");
    }
}
