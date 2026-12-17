// codechi:test rit
//! JSON callers answers over a real index with certain and name-only callers.
use ::store::location::database_path;
use ::store::schema::INDEXED_AT_COMMIT_KEY;
use ::store::{Store, StoreBatch};
use ::tool_nav::handlers::callers::handle_callers::handle_callers;
use ::tool_support::project::IndexedProject;
use serde_json::{json, Value};

use super::indexed_repo::IndexedRepo;

fn fixture() -> IndexedRepo {
    let mut files = vec![
        ("target.ts".to_string(), "export function crossTarget() { return 1; }\nexport function localCaller() { crossTarget(); }\n".to_string()),
        ("caller.ts".to_string(), "export function crossCaller() { crossTarget(); }\n".to_string()),
    ];
    files.extend((0..500).map(|i| (format!("filler/file{i}.ts"), "// filler\n".to_string())));
    let refs: Vec<_> = files.iter().map(|(path, text)| (path.as_str(), text.as_str())).collect();
    let repo = IndexedRepo::new("callers-json", &refs);
    let store = Store::open_writer(&database_path(repo.root())).unwrap();
    store.begin_index_job(1000).unwrap();
    store.finish_index_job(&StoreBatch::default(), &[(INDEXED_AT_COMMIT_KEY, "fixture-revision")], 1000).unwrap();
    repo
}

fn answer(project: &IndexedProject, args: Value) -> String {
    let result = handle_callers(project, args.as_object().unwrap(), None);
    assert_eq!(result.content.len(), 1);
    result.content[0].text.clone()
}

fn json_answer(project: &IndexedProject, args: Value) -> (String, Value) {
    let text = answer(project, args);
    let parsed = serde_json::from_str(&text);
    assert!(parsed.is_ok(), "expected JSON, got {text:?}");
    (text, parsed.unwrap())
}

#[test]
fn zit_found_callers_json_has_callers_and_edges() {
    let repo = fixture();
    let (text, value) = json_answer(&repo.project(), json!({"symbol": "crossTarget", "format": "json"}));
    let keys: Vec<_> = text.lines().filter_map(|line| {
        line.strip_prefix("  \"")?.split_once('"').map(|(key, _)| key)
    }).collect();
    assert_eq!(keys, ["symbol", "targets", "ambiguous", "aggregation", "filteredOut", "definitions", "callers", "total", "limit", "truncated", "completeness", "indexState"]);
    assert!(text.starts_with("{\n") && text.ends_with("\n}"));
    assert_eq!(value["symbol"], "crossTarget");
    assert_eq!(value["ambiguous"], false);
    assert_eq!(value["aggregation"], "definition");
    assert_eq!(value["total"], 2);
    assert_eq!(value["limit"], json!(20));
    assert!(text.lines().any(|line| line == "  \"limit\": 20,"));
    assert_eq!(value["truncated"], false);
    let definition = &value["definitions"][0];
    let callers = definition["callers"].as_array().unwrap();
    let union = value["callers"].as_array().unwrap();
    assert_eq!(callers.len(), 2);
    assert_eq!(union.len(), 2);
    assert_eq!(definition["total"], 2);
    assert_eq!(definition["limit"], 20);
    assert_eq!(definition["truncated"], false);
    for name in ["crossCaller", "localCaller"] {
        let entry = callers.iter().find(|entry| entry["name"] == name).unwrap();
        assert!(entry["id"].is_string());
        assert_eq!(entry["relationships"], json!(["calls"]));
        assert!(!entry["lines"].as_array().unwrap().is_empty());
        assert_eq!(entry["recursive"], false);
        let union_entry = union.iter().find(|entry| entry["name"] == name).unwrap();
        assert!(union_entry.get("id").is_none());
        let edge = definition["edges"].as_array().unwrap().iter().find(|edge| edge["source"] == entry["id"]).unwrap();
        assert!(edge.get("provenance").is_some());
    }
    for edge in definition["edges"].as_array().unwrap() {
        assert!(edge.get("provenance").is_some());
        assert!(edge.get("confidence").is_none());
        assert!(edge.get("nameOnly").is_none());
    }
    assert_eq!(value["completeness"], json!({"complete": false, "reasons": [{"kind": "name-only", "detail": "1 edge bound by name only"}]}));
    let state = value["indexState"].as_array().unwrap();
    assert!(!state.is_empty());
    assert!(state[0].get("folder").is_some());
    assert_eq!(state[0]["revision"], "fixture-revision");
    assert_eq!(state[0]["writes"], Store::open_writer(&database_path(repo.root())).unwrap().write_count().unwrap());
}

#[test]
fn zit_callers_json_fallback_read_is_not_indexed() {
    let repo = IndexedRepo::new("callers-json-fallback", &[
        ("src/lib.rs", "pub fn target() {}\n"),
        (super::tool_completeness::FALLBACK_PATH, super::tool_completeness::FALLBACK_SOURCE),
    ]);
    let project = repo.project();
    super::tool_completeness::assert_fallback_record(project.graph().store());
    let (_, value) = json_answer(&project, json!({"symbol": "target", "format": "json"}));
    assert_eq!(value["completeness"], json!({"complete": false, "reasons": [{"kind": "not-indexed", "detail": "1 file not in the index"}]}));
}

#[test]
fn zit_callers_json_lists_a_gone_caller_file() {
    let repo = fixture();
    std::fs::remove_file(repo.root().join("caller.ts")).unwrap();
    let (_, value) = json_answer(&repo.project(), json!({"symbol": "crossTarget", "format": "json"}));
    assert!(value["callers"].as_array().unwrap().iter().any(|caller| caller["name"] == "crossCaller"));
    assert_eq!(value["staleFiles"], json!(["caller.ts"]));
}

#[test]
fn zit_callers_json_limit_cut() {
    let repo = fixture();
    let (_, value) = json_answer(&repo.project(), json!({"symbol": "crossTarget", "format": "json", "limit": 1}));
    assert_eq!(value["total"], 2);
    assert_eq!(value["limit"], 1);
    assert_eq!(value["truncated"], true);
    assert_eq!(value["callers"].as_array().unwrap().len(), 1);
    assert_eq!(value["definitions"][0]["callers"].as_array().unwrap().len(), 1);
    assert_eq!(value["completeness"]["complete"], false);
    assert!(value["completeness"]["reasons"].as_array().unwrap().contains(&json!({"kind": "cut-short", "detail": "cut short by the limit of 1"})));
}

#[test]
fn zit_missing_callers_json_has_empty_results() {
    let repo = IndexedRepo::new("callers-json-missing", &[("target.ts", "export function target() {}\n")]);
    let store = Store::open_writer(&database_path(repo.root())).unwrap();
    let mut file = store.file_by_path("target.ts").unwrap().unwrap();
    file.errors = Some(vec![::shared::ExtractionError {
        message: "extraction failed".into(), file_path: Some("target.ts".into()),
        line: None, column: None, severity: ::shared::Severity::Error, code: Some("parse_error".into()),
    }]);
    store.begin_index_job(1000).unwrap();
    store.finish_index_job(&StoreBatch { files: &[file], ..StoreBatch::default() }, &[(INDEXED_AT_COMMIT_KEY, "fixture-revision")], 1000).unwrap();
    let (_, value) = json_answer(&repo.project(), json!({"symbol": "NoSuchCallersSymbol", "format": "json"}));
    assert_eq!(value["targets"], json!([]));
    assert_eq!(value["definitions"], json!([]));
    assert_eq!(value["callers"], json!([]));
    assert_eq!(value["total"], 0);
    assert_eq!(value["truncated"], false);
    assert!(value["note"].as_str().unwrap().starts_with("No symbol \"NoSuchCallersSymbol\" found in the index"));
    assert_eq!(value["completeness"], json!({"complete": false, "reasons": [{"kind": "not-indexed", "detail": "1 file not in the index"}]}));
    assert_eq!(value["indexState"][0]["revision"], "fixture-revision");
}

fn format_case(format: Value, refusal: Option<&str>) {
    let repo = IndexedRepo::new("callers-json-format", &[
        ("target.ts", "export function crossTarget() {}\n"),
        ("caller.ts", "export function crossCaller() { crossTarget(); }\n"),
    ]);
    let store = Store::open_writer(&database_path(repo.root())).unwrap();
    store.begin_index_job(1000).unwrap();
    store.finish_index_job(&StoreBatch::default(), &[(INDEXED_AT_COMMIT_KEY, "fixture-revision")], 1000).unwrap();
    let project = repo.project();
    let actual = answer(&project, json!({"symbol": "crossTarget", "format": format}));
    match refusal {
        Some(expected) => assert_eq!(actual, expected),
        None => assert_eq!(actual, answer(&project, json!({"symbol": "crossTarget"}))),
    }
}

macro_rules! format_cases {
    ($($name:ident: $format:expr => $text:expr),+ $(,)?) => {
        $(#[test] fn $name() { format_case($format, $text); })+
    };
}
format_cases! {
    zit_callers_json_format_text_matches_default: json!("text") => None,
    zit_callers_json_format_null_matches_default: Value::Null => None,
    zit_callers_json_format_xml_refused: json!("xml") => Some("✗ format must be text or json, got \"xml\""),
    zit_callers_json_format_number_refused: json!(3) => Some("✗ format must be text or json."),
}
