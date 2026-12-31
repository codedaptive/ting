// codechi:test rit
use super::tests_command;
use crate::nav_commands::support::NavArgs;
use serde_json::{json, Value};
use crate::nav_commands::support::{empty_file_record, write_empty_files};
use ::shared::{FileRecord, Language};
use ::tool_support::project::test_project::TestProject;

mod integration {
    use super::*;

    #[test]
    fn zit_indexed_declarations_override_paths_and_filter_by_exact_level() {
        let files = [
            FileRecord { test_level: Some("zut-2".into()), ..empty_file_record("src/a.rs", Language::Rust, 1) },
            empty_file_record("src/b.rs", Language::Rust, 1),
            empty_file_record("tests/c.rs", Language::Rust, 1),
            FileRecord { test_level: Some("zit".into()), ..empty_file_record("tests/d.rs", Language::Rust, 1) },
        ];
        let fixture = TestProject::with_rows("tests-list", &[], &[], &files, false);
        write_empty_files(fixture.root(), &files);
        let project = fixture.open();
        let run = |level: Option<&str>| {
            let mut args = NavArgs::default();
            args.options.insert("--json".into(), "true".into());
            if let Some(word) = level {
                args.options.insert("--level".into(), word.into());
            }
            let mut out = Vec::new();
            tests_command(&project, &args, &mut out).unwrap();
            serde_json::from_slice::<Value>(&out).unwrap()
        };
        let all = run(None);
        assert_eq!(all["tests"], json!([
            {"path": "src/a.rs", "level": "zut-2", "source": "declared"},
            {"path": "tests/c.rs", "level": null, "source": "by-path"},
            {"path": "tests/d.rs", "level": "zit", "source": "declared"}
        ]));
        assert!(all["indexState"].is_array());
        assert_eq!(run(Some("zut-2"))["tests"], json!([all["tests"][0]]));
        assert_eq!(run(Some("zut"))["tests"], json!([]));
    }

    #[test]
    fn zit_unfinished_index_reports_waiting_references() {
        let fixture = TestProject::with_rows("tests-list-waiting", &[], &[], &[], false);
        fixture.leave_unfinished(2);
        let detail = format!("the index's last build or sync did not finish in {}, and a sync is finishing it: 2 references wait for resolution", fixture.root().display());
        let project = fixture.open();
        let mut args = NavArgs::default();
        args.options.insert("--json".into(), "true".into());
        let mut out = Vec::new();
        tests_command(&project, &args, &mut out).unwrap();
        let answer: Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(
            answer["completeness"]["reasons"][0]["detail"],
            detail
        );
        out.clear();
        tests_command(&project, &NavArgs::default(), &mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        let expected = format!("May be missing edges: {detail}");
        assert!(text.lines().any(|line| line == expected), "{text}");
    }
}
