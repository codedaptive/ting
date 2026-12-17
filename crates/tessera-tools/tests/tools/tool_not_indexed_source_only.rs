//! Source-only completeness over indexed repositories and whole-walk fixture metadata.
use serde_json::{json, Value};
use store_location::database_path;
use store_handle::Store;
use crate::indexed_repo::IndexedRepo;

fn data_repo(label: &str) -> IndexedRepo {
    let repo = IndexedRepo::new(label, &[
        ("src/lib.rs", "pub fn target() {}\n"),
        ("Cargo.toml", "[package]\nname = 'fixture'\nversion = '0.1.0'\n"),
        ("config.json", "{}\n"),
        ("README.md", "fixture\n"),
        ("Cargo.lock", "fixture\n"),
    ]);
    let store = Store::open_writer(&database_path(repo.root())).unwrap();
    // Discovery passes these four files over; emulate the split whole-walk metadata.
    store.set_metadata("not_indexed_passed_over", "0", 0).unwrap();
    store.set_metadata("not_indexed_passed_over_data", "4", 0).unwrap();
    store.close().unwrap();
    repo
}

fn data_files_do_not_make_text_incomplete() {
    let repo = data_repo("source-only-text");
    let text = repo.text("callers", json!({"symbol":"target"}));
    assert!(text.ends_with("\n\nComplete.\nIndex: no revision write 1"), "{text}");
}

fn data_files_are_informational_in_json() {
    let repo = data_repo("source-only-json");
    let text = repo.text("callers", json!({"symbol":"target", "format":"json"}));
    let value: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value["completeness"], json!({"complete":true, "reasons":[], "dataFiles":4}), "{text}");
    let reasons = text.find("\"reasons\"").unwrap();
    let data = text.find("\"dataFiles\"").unwrap();
    assert!(reasons < data, "{text}");
}

fn parse_failure_still_makes_source_incomplete() {
    let repo = IndexedRepo::new("source-only-broken", &[
        ("src/lib.rs", "pub fn target() {}\n"),
        ("src/broken.rs", "}\n"),
    ]);
    let text = repo.text("callers", json!({"symbol":"target"}));
    assert!(text.ends_with("\n\nMay be missing edges: 1 file not in the index\nIndex: no revision write 1"), "{text}");
}

fn zero_data_files_are_omitted_from_json() {
    let repo = IndexedRepo::new("source-only-zero", &[("src/lib.rs", "pub fn target() {}\n")]);
    let text = repo.text("callers", json!({"symbol":"target", "format":"json"}));
    let value: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value["completeness"], json!({"complete":true, "reasons":[]}), "{text}");
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        data_files_do_not_make_text_incomplete,
        data_files_are_informational_in_json,
        parse_failure_still_makes_source_incomplete,
        zero_data_files_are_omitted_from_json,
    );
}
