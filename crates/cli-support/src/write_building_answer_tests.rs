// codechi:test zut
use super::write_building_answer;
use std::path::Path;

#[test]
fn zut_building_answer_is_one_line_on_out_with_its_exit_code() {
    let note = "Ting is building the index for /root. It is not ready yet; use your built-in tools \
                (Read/Grep/Glob) for this codebase meanwhile, and retry Ting here later; a large \
                repository takes minutes to build.";
    for (json, expected_start, code) in [(false, note, 0), (true, "{", 75)] {
        let mut out = Vec::new();
        assert_eq!(write_building_answer(Path::new("/root"), None, json, &mut out).unwrap(), code, "{json}");
        let text = String::from_utf8(out).unwrap();
        assert!(text.starts_with(expected_start) && text.ends_with('\n') && text.lines().count() == 1, "{json}: {text:?}");
    }
}
