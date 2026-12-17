//! JSON impact answers over a real index with certain and name-only callers.
use ::store_location::database_path;
use ::graph_data::status::INDEXED_AT_COMMIT_KEY;
use ::store_handle::Store;
use ::graph_data::StoreBatch;
use ::tool_nav_impact::impact::handle_impact::handle_impact;
use ::tool_support_project::IndexedProject;
use serde_json::{json, Value};

use super::indexed_repo::IndexedRepo;
use super::tool_index_state::mark_parse_failure;

fn fixture() -> IndexedRepo {
    let repo = IndexedRepo::new(
        "impact-json",
        &[
            ("target.ts", "export function crossTarget() { return 1; }\nexport function localCaller() { crossTarget(); }\n"),
            ("caller.ts", "export function crossCaller() { crossTarget(); }\n"),
        ],
    );
    let store = Store::open_writer(&database_path(repo.root())).unwrap();
    store.begin_index_job(1000).unwrap();
    store
        .finish_index_job(
            &StoreBatch::default(),
            &[(INDEXED_AT_COMMIT_KEY, "fixture-revision")],
            1000,
        )
        .unwrap();
    repo
}

fn answer(project: &IndexedProject, args: Value) -> String {
    let result = handle_impact(project, args.as_object().unwrap(), None);
    assert_eq!(result.content.len(), 1);
    result.content[0].text.clone()
}

fn json_answer(project: &IndexedProject, symbol: &str) -> (String, Value) {
    let text = answer(project, json!({"symbol": symbol, "format": "json"}));
    let parsed = serde_json::from_str(&text);
    assert!(parsed.is_ok(), "expected JSON, got {text:?}");
    (text, parsed.unwrap())
}

mod found;
use found::*;

fn zit_impact_json_fallback_read_is_not_indexed() {
    let repo = IndexedRepo::new("impact-json-fallback", &[
        ("src/lib.rs", "pub fn target() {}\n"),
        (super::tool_completeness::FALLBACK_PATH, super::tool_completeness::FALLBACK_SOURCE),
    ]);
    let project = repo.project();
    super::tool_completeness::assert_fallback_record(project.graph().store());
    let (_, value) = json_answer(&project, "target");
    assert_eq!(value["completeness"], json!({"complete": false, "reasons": [{"kind": "not-indexed", "detail": "1 file not in the index"}]}));
}

fn zit_missing_impact_json_has_empty_results() {
    let repo = IndexedRepo::new(
        "impact-json-missing",
        &[("target.ts", "export function target() {}\n")],
    );
    mark_parse_failure(
        &Store::open_writer(&database_path(repo.root())).unwrap(),
        "target.ts",
        1000,
        &[(INDEXED_AT_COMMIT_KEY, "fixture-revision")],
    );
    let (_, value) = json_answer(&repo.project(), "NoSuchImpactSymbol");
    assert_eq!(value["targets"], json!([]));
    assert_eq!(value["definitions"], json!([]));
    assert_eq!(value["nodeCount"], 0);
    assert_eq!(value["edgeCount"], 0);
    assert_eq!(value["affected"], json!([]));
    assert!(value["note"]
        .as_str()
        .unwrap()
        .starts_with("No symbol \"NoSuchImpactSymbol\" found in the index"));
    assert_eq!(
        value["completeness"],
        json!({
            "complete": false,
            "reasons": [{"kind": "not-indexed", "detail": "1 file not in the index"}]
        })
    );
    assert_eq!(value["indexState"][0]["revision"], "fixture-revision");
}

fn format_case(format: Value, refusal: Option<&str>) {
    let repo = IndexedRepo::new(
        "impact-json-format",
        &[
            ("target.ts", "export function crossTarget() {}\n"),
            (
                "caller.ts",
                "export function crossCaller() { crossTarget(); }\n",
            ),
        ],
    );
    let store = Store::open_writer(&database_path(repo.root())).unwrap();
    store.begin_index_job(1000).unwrap();
    store
        .finish_index_job(
            &StoreBatch::default(),
            &[(INDEXED_AT_COMMIT_KEY, "fixture-revision")],
            1000,
        )
        .unwrap();
    let project = repo.project();
    let actual = answer(&project, json!({"symbol": "crossTarget", "format": format}));
    match refusal {
        Some(expected) => assert_eq!(actual, expected),
        None => assert_eq!(actual, answer(&project, json!({"symbol": "crossTarget"}))),
    }
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    rows!(cases, format_case;
        zit_format_text_matches_default: (json!("text"), None),
        zit_format_null_matches_default: (Value::Null, None),
        zit_format_xml_refused: (json!("xml"), Some("✗ format must be text or json, got \"xml\"")),
        zit_format_number_refused: (json!(3), Some("✗ format must be text or json.")),
    );
    scenarios!(cases;
        zit_found_impact_json_marks_paths_and_edges,
        zit_impact_json_fallback_read_is_not_indexed,
        zit_missing_impact_json_has_empty_results,
    );
}
