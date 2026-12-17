// codechi:test rit
//! The affected command's no-files notice and `--filter` compile, both reached before the project is opened, and its
//! answer read in one state of an index.

use super::affected_report::affected_report;
use crate::nav_commands::support::NavArgs;
use ::cli_support::ASCII_GLYPHS;
use ::server_core::projects::ProjectHandle;
use ::shared::{Edge, EdgeKind, Language, NodeKind};
use ::store::{IndexCompletion, StateRead};
use crate::nav_commands::support::{empty_file_record, write_empty_files};
use ::tool_support::project::test_project::{node, TestProject};
use serde_json::{json, Value};
use std::sync::Arc;

fn options(pairs: &[(&str, &str)]) -> NavArgs {
    NavArgs {
        options: pairs.iter().map(|(key, value)| ((*key).to_string(), (*value).to_string())).collect(),
        positionals: Vec::new(),
    }
}

/// Runs with an opener that fails the test, since these paths never open the project: the result, stdout and
/// stderr.
fn run(changed: &[&str], pairs: &[(&str, &str)]) -> (Result<(), String>, String, String) {
    let changed: Vec<String> = changed.iter().map(|file| (*file).to_string()).collect();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let result = affected_report(&changed, &options(pairs), &ASCII_GLYPHS, &mut out, &mut err, None, &|| panic!("the project was opened"));
    (result, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn zut_no_files_prints_the_info_line() {
    assert_eq!(run(&[], &[]),
        (Ok(()), format!("{} No files provided. Use file arguments or --stdin.\n", ASCII_GLYPHS.info), String::new()));
}

#[test]
fn zut_no_files_under_quiet_prints_nothing() {
    assert_eq!(run(&[], &[("--quiet", "")]), (Ok(()), String::new(), String::new()));
}

#[test]
fn zut_no_files_stops_before_the_filter_is_compiled() {
    assert_eq!(run(&[], &[("--quiet", ""), ("--filter", "[")]), (Ok(()), String::new(), String::new()));
}

#[test]
fn zut_malformed_filter_fails_before_the_project_is_opened() {
    let (result, out, err) = run(&["src/a.ts"], &[("--filter", "[")]);
    let message = result.unwrap_err();
    assert!(message.starts_with("Invalid --filter pattern \"[\": "), "{message}");
    assert_eq!((out.as_str(), err.as_str()), ("", ""));
}

/// An index of `src/core.ts` and its dependents: `tests/fuzzy.test.ts` calls into it only by a fuzzy-bound edge,
/// `tests/both.test.ts` by one too and also through `src/mid.ts`, whose edges are certain. Each file is on disk,
/// empty, as its record says, so none is stale.
fn indexed() -> TestProject {
    let ts = Language::Typescript;
    let nodes = [
        node("core", NodeKind::Function, "src/core.ts", ts),
        node("mid", NodeKind::Function, "src/mid.ts", ts),
        node("fuzzy_spec", NodeKind::Function, "tests/fuzzy.test.ts", ts),
        node("both_spec", NodeKind::Function, "tests/both.test.ts", ts),
    ];
    let edge = |source: &str, target: &str, metadata: Value| Edge {
        source: source.into(),
        target: target.into(),
        kind: EdgeKind::Calls,
        metadata: metadata.as_object().cloned(),
        line: Some(1),
        column: None,
        provenance: None,
    };
    let fuzzy = || json!({"resolvedBy": "fuzzy", "confidence": 0.5});
    let edges = [
        edge("fuzzy_spec", "core", fuzzy()),
        edge("both_spec", "core", fuzzy()),
        edge("mid", "core", Value::Null),
        edge("both_spec", "mid", Value::Null),
    ];
    let files: Vec<_> = nodes.iter().map(|n| empty_file_record(&n.file_path, ts, 1)).collect();
    let project = TestProject::with_rows("affected-report", &nodes, &edges, &files, false);
    write_empty_files(project.root(), &files);
    project
}

mod integration {
    use super::*;

    #[test]
    fn zit_affected_report_reads_one_state() {
        let project = indexed();
        let open = || Ok(Arc::new(project.open()) as Arc<dyn ProjectHandle>);
        let opening = "Tests reached through the code graph, not tests shown to cover the change.\n";
        let uncertain = " [reached only through uncertain edges]";
        // The index records no revision; whether its last job finished and its write count come from it.
        let opened = project.open();
        let StateRead::Read { states, .. } = opened.read_state(|_| Ok(())).unwrap() else { panic!("unsettled") };
        opened.close().unwrap();
        let state = &states[0];
        assert_eq!(state.recorded_revision, None);
        let unfinished = match state.completion {
            IndexCompletion::Complete => "",
            _ => "; the index's last build or sync did not finish",
        };
        let end = format!("May be missing edges: 2 edges bound by name only{unfinished}\nIndex: no revision write {}\n", state.writes);
        let heading = format!("{opening}\nAffected test files (2):\n\n");
        // (row, options, expected stdout, expected stderr)
        let rows: Vec<(&str, &[(&str, &str)], String, String)> = vec![
            ("text", &[],
                format!("{heading}  tests/both.test.ts\n  tests/fuzzy.test.ts{uncertain}\n\n{end}"),
                String::new()),
            ("a certain path past the depth", &[("--depth", "1")],
                format!("{heading}  tests/both.test.ts{uncertain}\n  tests/fuzzy.test.ts{uncertain}\n\n\
                    {end}"),
                String::new()),
            ("quiet: entries on stdout, the mark and end lines on stderr", &[("--quiet", "")],
                "tests/both.test.ts\ntests/fuzzy.test.ts\n".to_string(),
                format!("Reached only through uncertain edges: tests/fuzzy.test.ts\n{end}")),
        ];
        let changed = ["src/core.ts".to_string()];
        for (row, pairs, expected_out, expected_err) in rows {
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let result =
                affected_report(&changed, &options(pairs), &ASCII_GLYPHS, &mut out, &mut err, None, &open);
            let printed = (String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
            assert_eq!((result, printed), (Ok(()), (expected_out, expected_err)), "{row}");
        }
        let mut out = Vec::new();
        let result = affected_report(&["src/core.ts".to_string()], &options(&[("--json", "")]), &ASCII_GLYPHS, &mut out, &mut Vec::new(), None, &open);
        let answer: Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(result, Ok(()));
        assert_eq!(
            (&answer["affectedTests"], &answer["totalDependentsTraversed"], &answer["basis"], &answer["completeness"]["complete"]),
            (&json!(["tests/both.test.ts", "tests/fuzzy.test.ts"]), &json!(3), &json!("graph-reachability"), &json!(false))
        );
        assert_eq!(answer["indexState"][0]["writes"], json!(state.writes));
        assert_eq!(answer["uncertainTests"], json!(["tests/fuzzy.test.ts"]));
    }
}
