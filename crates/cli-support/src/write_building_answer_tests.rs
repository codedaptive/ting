// codechi:test zut
use super::write_building_answer;
use serde_json::json;
use std::path::Path;

#[test]
fn building_answer_writes_one_line_and_returns_the_format_exit_code() {
    let note = "Ting is building the index for /root. It is not ready yet; use your built-in tools \
                (Read/Grep/Glob) for this codebase meanwhile, and retry Ting here later; a large \
                repository takes minutes to build.";
    let object = json!({"indexBuild": "building", "root": "/root", "message": note});
    for (json, expected, code) in [(false, format!("{note}\n"), 0), (true, format!("{object}\n"), 75)] {
        let mut out = Vec::new();
        assert_eq!(write_building_answer(Path::new("/root"), json, &mut out).unwrap(), code, "json={json}");
        assert_eq!(out, expected.as_bytes(), "json={json}");
    }
}
