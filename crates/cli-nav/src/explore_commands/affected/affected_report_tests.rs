// codechi:test rit

use super::affected_report::affected_report;
use crate::nav_commands::support::NavArgs;
use ::cli_support::{Answered, ASCII_GLYPHS};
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

fn run(changed: &[&str], pairs: &[(&str, &str)]) -> (Result<Answered, String>, String, String) {
    let changed: Vec<String> = changed.iter().map(|file| (*file).to_string()).collect();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let result = affected_report(&changed, &options(pairs), &ASCII_GLYPHS, &mut out, &mut err, false, &|| panic!("the project was opened"));
    (result, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn zut_no_files_prints_the_info_line() {
    assert_eq!(run(&[], &[]),
        (Ok(Answered::from(0)), format!("{} No files provided. Use file arguments or --stdin.\n", ASCII_GLYPHS.info), String::new()));
}

#[test]
fn zut_no_files_under_quiet_prints_nothing() {
    assert_eq!(run(&[], &[("--quiet", "")]), (Ok(Answered::from(0)), String::new(), String::new()));
}

#[test]
fn zut_no_files_stops_before_the_filter_is_compiled() {
    assert_eq!(run(&[], &[("--quiet", ""), ("--filter", "[")]), (Ok(Answered::from(0)), String::new(), String::new()));
}

#[test]
fn zut_malformed_filter_fails_before_the_project_is_opened() {
    let (result, out, err) = run(&["src/a.ts"], &[("--filter", "[")]);
    let message = result.unwrap_err();
    assert!(message.starts_with("Invalid --filter pattern \"[\": "), "{message}");
    assert_eq!((out.as_str(), err.as_str()), ("", ""));
}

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
    fn zit_unfinished_index_reports_waiting_references() {
        let fixture = indexed();
        fixture.leave_unfinished(2);
        let detail = format!("the index's last build or sync did not finish in {}, and a sync is finishing it: 2 references wait for resolution", fixture.root().display());
        let run = |pairs: &[(&str, &str)]| {
            let mut out = Vec::new();
            affected_report(
                &["src/core.ts".into()],
                &options(pairs),
                &ASCII_GLYPHS,
                &mut out,
                &mut Vec::new(),
                false,
                &|| Ok(Arc::new(fixture.open())),
            ).unwrap();
            String::from_utf8(out).unwrap()
        };
        let answer: Value = serde_json::from_str(&run(&[("--json", "")])).unwrap();
        assert_eq!(
            answer["completeness"]["reasons"][1]["detail"],
            detail
        );
        let text = run(&[]);
        let expected = format!("May be missing edges: 2 edges bound by name only; {detail}");
        assert!(text.lines().any(|line| line == expected), "{text}");
    }

    #[test]
    fn zit_affected_report_reads_one_state() {
        let project = indexed();
        let open = || Ok(Arc::new(project.open()) as Arc<dyn ProjectHandle>);
        let opening = "Tests reached through the code graph, not tests shown to cover the change.\n";
        let uncertain = " [reached only through uncertain edges]";
        let opened = project.open();
        let StateRead::Read { states, .. } = opened.read_state(|_| Ok(())).unwrap() else { panic!("unsettled") };
        opened.close().unwrap();
        let state = &states[0];
        assert_eq!(state.recorded_revision, None);
        let unfinished = match state.completion {
            IndexCompletion::Complete => String::new(),
            _ => format!("; the index's last build or sync did not finish in {}, and a sync is finishing it", project.root().display()),
        };
        let end = format!("May be missing edges: 2 edges bound by name only{unfinished}\nIndex: no revision write {}\n", state.writes);
        let heading = format!("{opening}\nAffected test files (2):\n\n");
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
                affected_report(&changed, &options(pairs), &ASCII_GLYPHS, &mut out, &mut err, false, &open);
            let printed = (String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
            assert_eq!((result, printed), (Ok(Answered::from(0)), (expected_out, expected_err)), "{row}");
        }
        let mut out = Vec::new();
        let result = affected_report(&["src/core.ts".to_string()], &options(&[("--json", "")]), &ASCII_GLYPHS, &mut out, &mut Vec::new(), false, &open);
        let answer: Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(result, Ok(Answered::from(0)));
        assert_eq!(
            (&answer["affectedTests"], &answer["totalDependentsTraversed"], &answer["basis"], &answer["completeness"]["complete"]),
            (&json!(["tests/both.test.ts", "tests/fuzzy.test.ts"]), &json!(3), &json!("graph-reachability"), &json!(false))
        );
        assert_eq!(answer["indexState"][0]["writes"], json!(state.writes));
        assert_eq!(answer["uncertainTests"], json!(["tests/fuzzy.test.ts"]));
    }
}
