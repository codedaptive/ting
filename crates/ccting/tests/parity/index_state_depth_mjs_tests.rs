// codechi:test zit
use std::path::Path;
use std::process::Command;

use crate::test_dir::TestDir;

#[test]
fn zit_index_state_depth_mjs() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/parity/bin/index_state_depth.mjs");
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
    let rooted = [
        ("initialized at the root", r#"{"initialized":true,"projectPath":"/r","indexState":[{"folder":"/r","revision":"a1"},{"folder":"/r/a","revision":"b2"}]}"#, "/r", 0, "2\n", ""),
        ("not initialized", r#"{"initialized":false,"version":"1.1.4","projectPath":"/r","indexPath":"/r/.ccting","lastIndexed":null}"#, "/r", 1, "", "initialized false"),
        ("another project", r#"{"initialized":true,"projectPath":"/other","indexState":[{"folder":"/other","revision":"a1"}]}"#, "/r", 1, "", "projectPath /other"),
        ("three arguments", r#"{"initialized":true,"projectPath":"/r","indexState":[]}"#, "/r /r", 2, "", ""),
    ];
    let run = |contents: Option<&str>, pass_file: bool, extra: &str| {
        let dir = TestDir::new("index-state-depth");
        if let Some(contents) = contents {
            dir.write("status.json", contents);
        }
        let mut command = Command::new("node");
        command.arg(&script);
        if pass_file {
            command.arg(dir.path.join("status.json"));
        }
        command.args(extra.split_whitespace()).output().unwrap()
    };
    for (name, contents, pass_file, code, stdout) in cases {
        let output = run(contents, pass_file, "");
        assert_eq!(output.status.code(), Some(code), "{name}: {}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(output.stdout, stdout.as_bytes(), "{name}");
        if code == 1 {
            assert!(!output.stderr.is_empty(), "{name}");
        }
    }
    for (name, contents, extra, code, stdout, why) in rooted {
        let output = run(Some(contents), true, extra);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(code), "{name}: {stderr}");
        assert_eq!(output.stdout, stdout.as_bytes(), "{name}");
        assert!(stderr.contains(why), "{name}: {stderr}");
    }
    let linked = [
        ("root links to the project", "real", "link", 0, "1\n"),
        ("project links to the root", "link", "real", 0, "1\n"),
        ("root links to another project", "other", "link", 1, ""),
    ];
    for (name, project, root, code, stdout) in linked {
        let dir = TestDir::new("index-state-depth-link");
        for folder in ["real", "other"] {
            std::fs::create_dir(dir.path.join(folder)).unwrap();
        }
        std::os::unix::fs::symlink(dir.path.join("real"), dir.path.join("link")).unwrap();
        let status = serde_json::json!({"initialized": true, "projectPath": dir.path.join(project), "indexState": [{}]});
        dir.write("status.json", &status.to_string());
        let output = Command::new("node")
            .arg(&script)
            .arg(dir.path.join("status.json"))
            .arg(dir.path.join(root))
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(code), "{name}: {}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(output.stdout, stdout.as_bytes(), "{name}");
    }
}
