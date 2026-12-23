// codechi:test zit
use std::path::Path;
use std::process::Command;

use crate::test_dir::TestDir;

#[test]
fn zit_index_state_depth_mjs() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/parity/scenarios/lineage/index_state_depth.mjs");
    let cases = [
        ("one entry", Some(r#"{"indexState":[{"folder":"/r","revision":"a1"}]}"#), true, 0, "1\n"),
        ("three entries", Some(r#"{"completeness":"complete","indexState":[{"folder":"/r","revision":"a1"},{"folder":"/r/a","revision":"b2"},{"folder":"/r/a/b","revision":"c3"}]}"#), true, 0, "3\n"),
        ("empty", Some(r#"{"indexState":[]}"#), true, 0, "0\n"),
        ("guidance", Some(r#"{"message":"This folder is nine levels deep ..."}"#), true, 1, ""),
        ("not an array", Some(r#"{"indexState":{"folder":"/r"}}"#), true, 1, ""),
        ("invalid json", Some("not json"), true, 1, ""),
        ("missing file", None, true, 1, ""),
        ("no argument", None, false, 2, ""),
    ];
    for (name, contents, pass_file, code, stdout) in cases {
        let dir = TestDir::new("index-state-depth");
        if let Some(contents) = contents {
            dir.write("status.json", contents);
        }
        let mut command = Command::new("node");
        command.arg(&script);
        if pass_file {
            command.arg(dir.path.join("status.json"));
        }
        let output = command.output().unwrap();
        assert_eq!(output.status.code(), Some(code), "{name}: {}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(output.stdout, stdout.as_bytes(), "{name}");
        if code == 1 {
            assert!(!output.stderr.is_empty(), "{name}");
        }
    }
}
