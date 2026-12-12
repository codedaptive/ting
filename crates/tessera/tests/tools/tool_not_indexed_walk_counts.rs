use serde_json::{json, Value};
use shared::test_support::TempDir;
use store::location::database_path;
use store::{LayeredStore, MetadataWrites, Store};
use tool_nav::handlers::callers::handle_callers::handle_callers;
use tool_nav::handlers::impact::handle_impact::handle_impact;
use tool_orphans::handlers::orphans::handle_orphans;
use tool_support::project::IndexedProject;

use crate::blast_repo::BlastRepo;
use crate::indexed_repo::IndexedRepo;

const IGNORED: &str = "not_indexed_ignored_paths";
const PASSED: &str = "not_indexed_passed_over";
const IGNORED_DATA: &str = "not_indexed_ignored_data";
const PASSED_DATA: &str = "not_indexed_passed_over_data";
const SOURCE: &str = "pub fn target() {}\n";

fn set_counts(store: &Store, ignored: &str, passed: &str, ignored_data: &str, passed_data: &str) {
    for (key, value) in [(IGNORED, ignored), (PASSED, passed), (IGNORED_DATA, ignored_data), (PASSED_DATA, passed_data)] {
        store.set_metadata(key, value, 0).unwrap();
    }
}

fn nav_case(case: &str, expected: &str) {
    let repo = IndexedRepo::new(&format!("walk-counts-{case}"), &[("src/lib.rs", SOURCE)]);
    let store = Store::open_writer(&database_path(repo.root())).unwrap();
    if case != "absent" {
        set_counts(&store, "3", "2", "0", "0");
    }
    store.close().unwrap();
    let project = repo.project();
    let symbol = if case == "missing" { "missing_symbol" } else { "target" };
    let args = json!({"symbol":symbol});
    let result = if case == "impact" {
        handle_impact(&project, args.as_object().unwrap(), None)
    } else {
        handle_callers(&project, args.as_object().unwrap(), None)
    };
    let answer = &result.content[0].text;
    assert!(!result.is_error, "{case}: {answer}");
    assert!(answer.lines().any(|line| line == expected), "{case}: expected {expected:?}, got {answer:?}");
}

macro_rules! nav_rows {
    ($($name:ident: ($case:literal, $expected:literal)),+ $(,)?) => {
        $(#[test] fn $name() { nav_case($case, $expected); })+
    };
}
nav_rows!(
    callers_found: ("found", "May be missing edges: 2 files not in the index"),
    callers_missing: ("missing", "May be missing edges: 2 files not in the index"),
    impact_found: ("impact", "May be missing edges: 2 files not in the index"),
    callers_absent: ("absent", "Complete."),
);

fn data_case(case: &str, ignored: &str, ignored_data: &str, passed_data: &str, expected: Value) {
    let repo = IndexedRepo::new(&format!("walk-data-{case}"), &[("src/lib.rs", SOURCE)]);
    let store = Store::open_writer(&database_path(repo.root())).unwrap();
    set_counts(&store, ignored, "0", ignored_data, passed_data);
    store.close().unwrap();
    let text = repo.text("callers", json!({"symbol":"target"}));
    assert!(text.contains("\n\nComplete.\nIndex:"), "{case}: {text}");
    let text = repo.text("callers", json!({"symbol":"target", "format":"json"}));
    let value: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value["completeness"], expected, "{case}: {text}");
}

macro_rules! data_rows {
    ($($name:ident: ($ignored:literal, $ignored_data:literal, $passed_data:literal, $expected:expr)),+ $(,)?) => {
        $(#[test] fn $name() { data_case(stringify!($name), $ignored, $ignored_data, $passed_data, $expected); })+
    };
}
data_rows!(
    legacy_ignored_paths_add_nothing: ("3", "0", "0", json!({"complete":true,"reasons":[]})),
    ignored_data: ("0", "3", "0", json!({"complete":true,"reasons":[],"dataFiles":3})),
    passed_data: ("0", "0", "2", json!({"complete":true,"reasons":[],"dataFiles":2})),
    data_counts_add: ("0", "3", "2", json!({"complete":true,"reasons":[],"dataFiles":5})),
);

#[test]
fn orphans_counts() {
    let repo = BlastRepo::new("walk-counts-orphans");
    repo.write("src/lib.rs", SOURCE);
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("src/lib.rs", "pub fn target() {}\npub fn orphaned() {}\n");
    repo.commit("add orphan");
    repo.index();
    let store = Store::open_writer(&database_path(&repo.root)).unwrap();
    set_counts(&store, "3", "2", "0", "0");
    store.close().unwrap();
    let result = handle_orphans(&repo.project(), json!({"base":"base"}).as_object().unwrap(), None);
    let answer = &result.content[0].text;
    assert!(!result.is_error, "{answer}");
    assert!(answer.lines().any(|line| line == "May be missing edges: 2 files not in the index"), "{answer}");
}

fn overlay_case(case: &str, top_counts: Option<(&str, &str, &str)>, expected: Value) {
    let base = IndexedRepo::new(&format!("walk-counts-base-{case}"), &[("src/lib.rs", SOURCE)]);
    let base_db = database_path(base.root());
    let writer = Store::open_writer(&base_db).unwrap();
    set_counts(&writer, "0", "2", "3", "1");
    writer.close().unwrap();
    let top = TempDir::new(&format!("walk-counts-top-{case}"));
    std::fs::create_dir_all(top.path.join("src")).unwrap();
    std::fs::write(top.path.join("src/lib.rs"), SOURCE).unwrap();
    let layer = LayeredStore::create(&database_path(&top.path), Box::new(Store::open_reader(&base_db).unwrap())).unwrap();
    if let Some((passed, ignored_data, passed_data)) = top_counts {
        for (key, value) in [(PASSED, passed), (IGNORED_DATA, ignored_data), (PASSED_DATA, passed_data)] {
            layer.set_metadata(key, value, 0).unwrap();
        }
    }
    drop(layer);
    let project = IndexedProject::open_overlay(&top.path, &[base.root().to_path_buf()]).unwrap();
    let result = handle_callers(&project, json!({"symbol":"target", "format":"json"}).as_object().unwrap(), None);
    let answer = &result.content[0].text;
    assert!(!result.is_error, "{case}: {answer}");
    let value: Value = serde_json::from_str(answer).unwrap();
    assert_eq!(value["completeness"], expected, "{case}: {answer}");
}

macro_rules! overlay_rows {
    ($($name:ident: ($case:literal, $counts:expr, $expected:expr)),+ $(,)?) => {
        $(#[test] fn $name() { overlay_case($case, $counts, $expected); })+
    };
}
overlay_rows!(
    overlay_inherits_base: ("base", None, json!({
        "complete": false,
        "reasons": [
            {"kind":"not-indexed","detail":"2 files not in the index"},
            {"kind":"incomplete-index",
             "detail": "the index's last build or sync did not finish, and a sync is finishing it"}
        ],
        "dataFiles": 4
    })),
    overlay_wins: ("top", Some(("4", "7", "2")), json!({
        "complete": false,
        "reasons": [
            {"kind":"not-indexed","detail":"4 files not in the index"},
            {"kind":"incomplete-index",
             "detail": "the index's last build or sync did not finish, and a sync is finishing it"}
        ],
        "dataFiles": 9
    })),
);
