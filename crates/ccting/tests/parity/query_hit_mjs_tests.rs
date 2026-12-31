// codechi:test zit
use std::path::Path;
use std::process::Command;

use crate::test_dir::TestDir;

#[test]
fn zit_query_hit_mjs() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/bin/query_hit.mjs");
    let cases = [
        ("exact hit among others", Some("{\"results\":[{\"node\":{\"name\":\"parityLineage0\"}},{\"node\":{\"name\":\"parityLineage2\"}}]}\n"), Some("parityLineage2"), 0),
        ("only fuzzy hits", Some("{\"results\":[{\"node\":{\"name\":\"parityLineage0\"}},{\"node\":{\"name\":\"parityLineage1\"}}]}\n"), Some("parityLineage2"), 1),
        ("prefix match", Some("{\"results\":[{\"node\":{\"name\":\"parityLineage10\"}}]}\n"), Some("parityLineage1"), 1),
        ("building", Some("{\"indexBuild\":\"building\",\"message\":\"building\"}\n"), Some("parityLineage1"), 1),
        ("unsettled answer, no results", Some("{\"completeness\":{\"complete\":false,\"reasons\":[{\"kind\":\"cut-short\",\"detail\":\"cut short by the index changing during all 3 reads\"}]},\"indexState\":[{\"folder\":\"/r\",\"revision\":\"a1\",\"writes\":3}]}\n"), Some("parityLineage1"), 1),
        ("empty results", Some("{\"results\":[]}\n"), Some("parityLineage1"), 1),
        ("stderr after exact hit", Some("{\"results\":[{\"node\":{\"name\":\"parityLineage1\"}}]}\n--- stderr ---\nwarning\n"), Some("parityLineage1"), 0),
        ("invalid json", Some("not json\n"), Some("parityLineage1"), 2),
        ("missing file", None, Some("parityLineage1"), 2),
        ("one argument", Some("{\"results\":[]}\n"), None, 2),
    ];
    let mut failed = Vec::new();
    for (name, contents, wanted, code) in cases {
        if std::panic::catch_unwind(|| {
            let dir = TestDir::new("query-hit");
            if let Some(contents) = contents {
                dir.write("answer.txt", &format!("{contents}--- exit 0 ---\n"));
            }
            let mut command = Command::new("node");
            command.arg(&script).arg(dir.path.join("answer.txt"));
            if let Some(wanted) = wanted {
                command.arg(wanted);
            }
            let output = command.output().unwrap();
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert_eq!(output.status.code(), Some(code), "{name}: {stderr}");
            assert!(output.stdout.is_empty(), "{name}: {:?}", output.stdout);
            if code == 2 {
                assert!(stderr.starts_with("query_hit: "), "{name}: {stderr}");
                assert_eq!(stderr.lines().count(), 1, "{name}: {stderr}");
            }
        }).is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
