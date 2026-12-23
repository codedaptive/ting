// codechi:test rit
use super::query_command;
use crate::nav_commands::support::NavArgs;
use ::cli_support::UNICODE_GLYPHS as G;
use ::shared::{Language, NodeKind};
use ::store::StateRead;
use ::tool_support::handlers::test_graph::symbol;
use crate::nav_commands::support::{empty_file_record, set_index_job, write_empty_files};
use ::tool_support::project::test_project::TestProject;
use serde_json::{json, Value};

fn answer(finished: bool, stale: bool, waiting: usize, json: bool) -> (String, u64, String) {
    let files = [empty_file_record("src/a.rs", Language::Rust, 1)];
    let p = TestProject::with_rows("nav-query-state", &[symbol("alpha", NodeKind::Function, "alpha", "src/a.rs", 1)], &[], &files, true);
    write_empty_files(p.root(), &files);
    if waiting > 0 {
        p.leave_unfinished(waiting);
    } else {
        set_index_job(p.root(), finished);
    }
    if stale {
        std::fs::write(p.root().join("src/a.rs"), "pub fn alpha() {}\n").unwrap();
    }
    let project = p.open();
    let options = if json { [("--json".to_string(), "true".to_string())].into_iter().collect() } else { Default::default() };
    let args = NavArgs { options, positionals: vec!["alpha".to_string()] };
    let mut out = Vec::new();
    let mut shown = Vec::new();
    assert_eq!(query_command(&project, &args, &G, &mut shown, &mut out, &mut Vec::new()), Ok(0));
    assert_eq!(shown, ["src/a.rs"]);
    let StateRead::Read { states, .. } = project.read_state(|_| Ok(())).unwrap() else { panic!("unsettled") };
    project.close().unwrap();
    (String::from_utf8(out).unwrap(), states[0].writes, p.root().display().to_string())
}

mod integration {
    use super::*;

    #[test]
    fn zit_query_carries_incomplete_index_alone_from_an_unfinished_index_and_nothing_from_a_finished_one() {
        let missing = "May be missing edges: the index's last build or sync did not finish in <root>, and a sync is finishing it\n";
        let rows: [(&str, bool, bool, usize, &str); 5] = [
            ("unfinished", false, false, 0, missing),
            ("finished: no completeness line and never Complete.", true, false, 0, ""),
            ("unfinished and stale", false, true, 0, "May be missing edges: the index's last build or sync did not finish in <root>, and a sync is finishing it\nStale: src/a.rs\n"),
            ("finished and stale", true, true, 0, "Stale: src/a.rs\n"),
            ("waiting", false, false, 2, "May be missing edges: the index's last build or sync did not finish in <root>, and a sync is finishing it: 2 references wait for resolution\n"),
        ];
        for (name, finished, stale, waiting, end) in rows {
            let (text, count, root) = answer(finished, stale, waiting, false);
            let hits = "\nSearch Results for \"alpha\":\n\nfunction    alpha\n  src/a.rs:1\n\n";
            let end = end.replace("<root>", &root);
            assert_eq!(text, format!("{hits}{end}Index: no revision write {count}\n"), "{name}");
        }
        let json_rows: [(&str, bool, bool, usize, &[&str]); 5] = [
            ("unfinished", false, false, 0, &["results", "completeness", "indexState"]),
            ("finished", true, false, 0, &["results", "indexState"]),
            ("unfinished and stale", false, true, 0, &["results", "completeness", "indexState", "staleFiles"]),
            ("finished and stale", true, true, 0, &["results", "indexState", "staleFiles"]),
            ("waiting", false, false, 2, &["results", "completeness", "indexState"]),
        ];
        for (name, finished, stale, waiting, keys) in json_rows {
            let (out, count, root) = answer(finished, stale, waiting, true);
            let value: Value = serde_json::from_str(&out).unwrap();
            assert_eq!(value.as_object().unwrap().keys().collect::<Vec<_>>(), keys, "{name}");
            assert_eq!(value["results"][0]["node"]["name"], "alpha", "{name}");
            if !finished {
                let detail = match waiting {
                    2 => format!("the index's last build or sync did not finish in {root}, and a sync is finishing it: 2 references wait for resolution"),
                    _ => format!("the index's last build or sync did not finish in {root}, and a sync is finishing it"),
                };
                assert_eq!(value["completeness"], json!({"complete": false, "reasons": [{"kind": "incomplete-index", "detail": detail}]}), "{name}");
            }
            assert_eq!((&value["indexState"][0]["revision"], &value["indexState"][0]["writes"]), (&Value::Null, &json!(count)), "{name}");
            if stale {
                assert_eq!(value["staleFiles"], json!(["src/a.rs"]), "{name}");
            }
        }
    }
}
