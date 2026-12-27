// codechi:test zit
use std::path::Path;
use std::process::Command;

use crate::test_dir::TestDir;

#[test]
fn zit_recorded_branch_mjs() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/bin/recorded_branch.mjs");
    let cases = [
        ("graph on branch", Some("{\"indexState\":[{\"folder\":\"parent\",\"graph\":\"g1\"}]}\n"), Some("parent"), 0, "yes\n"),
        ("branch without graph", Some("{\"indexState\":[{\"folder\":\"parent\"}]}\n"), Some("parent"), 0, "no\n"),
        ("graph on another folder", Some("{\"indexState\":[{\"folder\":\"other\",\"graph\":\"g1\"}]}\n"), Some("parent"), 0, "no\n"),
        ("no indexState", Some("{}\n"), Some("parent"), 0, "no\n"),
        ("stderr section", Some("{\"indexState\":[{\"folder\":\"parent\",\"graph\":\"g1\"}]}\n--- stderr ---\nwarning\n"), Some("parent"), 0, "yes\n"),
        ("not JSON", Some("not json\n"), Some("parent"), 2, ""),
        ("missing file", None, Some("parent"), 2, ""),
        ("one argument", Some("{}\n"), None, 2, ""),
    ];
    let mut failed = Vec::new();
    for (name, contents, branch, code, stdout) in cases {
        if std::panic::catch_unwind(|| {
            let dir = TestDir::new("recorded-branch");
            if let Some(contents) = contents {
                dir.write("answer.txt", &format!("{contents}--- exit 0 ---\n"));
            }
            let mut command = Command::new("node");
            command.arg(&script).arg(dir.path.join("answer.txt"));
            if let Some(branch) = branch {
                command.arg(branch);
            }
            let output = command.output().unwrap();
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert_eq!(output.status.code(), Some(code), "{name}: {stderr}");
            assert_eq!(String::from_utf8_lossy(&output.stdout), stdout, "{name}");
            if code == 2 {
                assert!(stderr.starts_with("recorded_branch: "), "{name}: {stderr}");
                assert_eq!(stderr.lines().count(), 1, "{name}: {stderr}");
            }
        })
        .is_err()
        {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
