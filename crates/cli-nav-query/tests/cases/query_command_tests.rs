//! `query` read from a memory graph (SPEC-ting-server rules 53 and 56): the text answer ends with the completeness
//! line from an unfinished index only, then a `Stale:` line per hit file that differs on disk, then the `Index:` line;
//! `--json` is one object of `results`, `completeness` (unfinished only), `indexState` and `staleFiles` (stale only).

use cli_nav_query::query_command;
use cli_nav_support::NavArgs;
use ::cli_support_terminal::UNICODE_GLYPHS as G;
use ::shared_model::{Language, NodeKind};
use graph_data::StateRead;
use ::project_fake::test_graph::symbol;
use project_fake::FakeProject;
use serde_json::{json, Value};

/// `query alpha` (with `--json` when `json`) on a project of one function `alpha` in `src/a.rs`, whose index job is
/// `finished` or begun and not finished, and whose `src/a.rs` is on disk empty, as its record says, or differs from it
/// when `stale`; with the write count its index shows, read back.
fn answer(finished: bool, stale: bool, json: bool) -> (String, u64) {
    let files = [project_fake::record("src/a.rs", Language::Rust, "", 1)];
    let mut p = FakeProject::seeded("nav-query-state", &graph_data::StoreBatch {
        nodes: &[symbol("alpha", NodeKind::Function, "alpha", "src/a.rs", 1)], edges: &[], files: &files, references: &[],
    }, 1, true).unwrap();
    for file in &files { p.put(&file.path, ""); }
    if !finished { p.stamp(graph_data::status::INDEX_INCOMPLETE_KEY, "1000"); }
    if stale {
        p.put("src/a.rs", "pub fn alpha() {}\n");
    }
    let project = &p;
    let options = if json { [("--json".to_string(), "true".to_string())].into_iter().collect() } else { Default::default() };
    let args = NavArgs { options, positionals: vec!["alpha".to_string()] };
    let mut out = Vec::new();
    assert_eq!(query_command(project, &args, &G, &mut out, &mut Vec::new()), Ok(0));
    let StateRead::Read { states, .. } = (project as &dyn tool_protocol::ProjectHandle).read_state(|_| Ok(())).unwrap() else { panic!("unsettled") };

    (String::from_utf8(out).unwrap(), states[0].writes)
}

mod integration {
    use super::*;

    #[test]
    fn zit_query_carries_incomplete_index_alone_from_an_unfinished_index_and_nothing_from_a_finished_one() {
        let missing = "May be missing edges: the index's last build or sync did not finish\n";
        let rows: [(&str, bool, bool, &str); 4] = [
            ("unfinished", false, false, missing),
            ("finished: no completeness line and never Complete.", true, false, ""),
            ("unfinished and stale", false, true, "May be missing edges: the index's last build or sync did not finish\nStale: src/a.rs\n"),
            ("finished and stale", true, true, "Stale: src/a.rs\n"),
        ];
        for (name, finished, stale, end) in rows {
            let (text, count) = answer(finished, stale, false);
            let hits = "\nSearch Results for \"alpha\":\n\nfunction    alpha\n  src/a.rs:1\n\n";
            assert_eq!(text, format!("{hits}{end}Index: no revision write {count}\n"), "{name}");
        }
        let incomplete = json!({"complete": false, "reasons": [{"kind": "incomplete-index", "detail": "the index's last build or sync did not finish"}]});
        let json_rows: [(&str, bool, bool, &[&str]); 4] = [
            ("unfinished", false, false, &["results", "completeness", "indexState"]),
            ("finished", true, false, &["results", "indexState"]),
            ("unfinished and stale", false, true, &["results", "completeness", "indexState", "staleFiles"]),
            ("finished and stale", true, true, &["results", "indexState", "staleFiles"]),
        ];
        for (name, finished, stale, keys) in json_rows {
            let (out, count) = answer(finished, stale, true);
            let value: Value = serde_json::from_str(&out).unwrap();
            assert_eq!(value.as_object().unwrap().keys().collect::<Vec<_>>(), keys, "{name}");
            assert_eq!(value["results"][0]["node"]["name"], "alpha", "{name}");
            if !finished {
                assert_eq!(value["completeness"], incomplete, "{name}");
            }
            assert_eq!((&value["indexState"][0]["revision"], &value["indexState"][0]["writes"]), (&Value::Null, &json!(count)), "{name}");
            if stale {
                assert_eq!(value["staleFiles"], json!(["src/a.rs"]), "{name}");
            }
        }
    }
}

#[test]
fn json_truncation_reports_the_numeric_limit_only_on_stderr() {
    let files = [project_fake::record("src/a.rs", Language::Rust, "", 2)];
    let nodes = [
        symbol("first", NodeKind::Function, "alpha", "src/a.rs", 1),
        symbol("second", NodeKind::Function, "alpha", "src/a.rs", 2),
    ];
    let mut p = FakeProject::seeded("query-cut", &graph_data::StoreBatch {
        nodes: &nodes, edges: &[], files: &files, references: &[],
    }, 1, true).unwrap();
    for file in &files { p.put(&file.path, ""); }
    let project = &p;
    for (limit, count, diagnostic) in [
        ("1x", 1, "Results truncated at 1; pass --limit to widen.\n"),
        ("-0", 0, "Results truncated at 0; pass --limit to widen.\n"),
        ("", 2, ""),
    ] {
        let args = NavArgs {
            options: [("--json".into(), "true".into()), ("--limit".into(), limit.into())].into_iter().collect(),
            positionals: vec!["alpha".into()],
        };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert_eq!(query_command(project, &args, &G, &mut out, &mut err), Ok(0));
        let answer: Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(answer["results"].as_array().unwrap().len(), count, "{limit}");
        assert_eq!(err, diagnostic.as_bytes(), "{limit}");
    }

}
