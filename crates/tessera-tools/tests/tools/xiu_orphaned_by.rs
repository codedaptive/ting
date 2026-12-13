use serde_json::{json, Value};
use ::tool_orphans::handlers::orphaned_by::answer_orphaned_by;

use crate::indexed_repo::IndexedRepo;
use crate::xiu_b_fixture::{answer, assert_files};

const RUST: &str = "fn alpha() { beta(); }\nfn beta() { gamma(); }\nfn gamma() {}\nfn root() { delta(); }\nfn delta() {}\n// delta is mentioned outside both functions\n";
const PYTHON: &str = "def alpha():\n    beta()\ndef beta():\n    gamma()\ndef gamma():\n    pass\ndef root():\n    delta()\ndef delta():\n    pass\n# delta is mentioned outside both functions\n";

fn check_orphaned(file: &str, source: &str, ids: &[&str], expected: Value) {
    let repo = IndexedRepo::new("xiu-orphaned", &[(file, source)]);
    let result = answer(&repo, answer_orphaned_by, json!({"symbols": ids, "format": "json"}));
    assert_eq!(result["ids"], json!(ids));
    assert_eq!(result["orphaned"], expected, "{result}");
    assert_files(&result, &[file]);
    if ids == ["src/chain.rs::root"] {
        assert_eq!(result["completeness"], json!({"complete":true,"reasons":[]}));
    }
}

fn zit_xiu_orphaned_parse_failed_file() {
    let repo = crate::xiu_b_fixture::repo();
    let store = ::store::Store::open_writer(&::store::location::database_path(repo.root())).unwrap();
    crate::tool_index_state::mark_parse_failure(&store, "src/a.rs", 1000, &[]);
    let result = answer(&repo, answer_orphaned_by, json!({
        "symbols":["src/reach.rs::unused"], "format":"json"
    }));
    assert_eq!(result["completeness"], json!({"complete":false,"reasons":[
        {"kind":"not-indexed","detail":"1 file not in the index"}
    ]}));
}

fn zit_xiu_orphaned_lookup() {
    let repo = IndexedRepo::new("xiu-orphaned-lookup", &[("src/a.rs", "fn duplicate() {}\n"), ("src/b.rs", "fn duplicate() {}\n")]);
    for (query, count) in [("duplicate", 2), ("missing_symbol_xyz", 0)] {
        let result = answer(&repo, answer_orphaned_by, json!({"symbols": [query], "format": "json"}));
        assert_eq!(result["candidates"].as_array().unwrap().len(), count, "{result}");
        if count == 0 {
            assert!(!result["not_found"].as_str().unwrap().is_empty());
            assert_eq!(result.as_object().unwrap().keys().filter(|key| *key != "indexState").count(), 2);
        } else {
            let ids: Vec<_> = result["candidates"].as_array().unwrap().iter().map(|c| c["id"].as_str().unwrap()).collect();
            assert!(ids.contains(&"src/a.rs::duplicate") && ids.contains(&"src/b.rs::duplicate"));
            assert_eq!(result.as_object().unwrap().keys().filter(|key| *key != "indexState").count(), 1);
        }
    }
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    rows!(cases, check_orphaned;
        zit_xiu_orphaned_rust_first: ("src/chain.rs", RUST, &["src/chain.rs::alpha"], json!([
            {"id":"src/chain.rs::beta","name":"beta","kind":"function","file":"src/chain.rs","start_line":2,"end_line":2}
        ])),
        zit_xiu_orphaned_rust_second: ("src/chain.rs", RUST, &["src/chain.rs::alpha", "src/chain.rs::beta"], json!([
            {"id":"src/chain.rs::gamma","name":"gamma","kind":"function","file":"src/chain.rs","start_line":3,"end_line":3}
        ])),
        zit_xiu_orphaned_rust_mention: ("src/chain.rs", RUST, &["src/chain.rs::root"], json!([])),
        zit_xiu_orphaned_python_first: ("chain.py", PYTHON, &["chain.py::alpha"], json!([
            {"id":"chain.py::beta","name":"beta","kind":"function","file":"chain.py","start_line":3,"end_line":4}
        ])),
        zit_xiu_orphaned_python_second: ("chain.py", PYTHON, &["chain.py::alpha", "chain.py::beta"], json!([
            {"id":"chain.py::gamma","name":"gamma","kind":"function","file":"chain.py","start_line":5,"end_line":6}
        ])),
        zit_xiu_orphaned_python_mention: ("chain.py", PYTHON, &["chain.py::root"], json!([])),
    );
    scenarios!(cases;
        zit_xiu_orphaned_parse_failed_file,
        zit_xiu_orphaned_lookup,
    );
}
