// codechi:test zit
use serde_json::{json, Value};
use ::tool_orphans::handlers::reachable::answer_reachable;

use crate::xiu_b_fixture::{answer, assert_files, repo};

fn check_reachable(id: &str, file: &str, reached: bool, outside: bool, callers: Value) {
    let repo = repo();
    let result = answer(&repo, answer_reachable, json!({"symbol": id, "format": "json"}));
    assert_eq!(result["id"], id);
    assert_eq!(result["reached"], reached, "{result}");
    assert_eq!(result["from_outside"], outside, "{result}");
    assert_eq!(result["by"], callers, "{result}");
    assert_files(&result, &[file]);
    match id {
        "src/reach.rs::unused" => assert_eq!(result["completeness"], json!({"complete":true,"reasons":[]})),
        "src/reach.rs::Foo::fmt" => assert_eq!(result["completeness"], json!({"complete":false,"reasons":[{"kind":"dynamic","detail":"dynamic dispatch can reach fmt"}]})),
        _ => {}
    }
}

#[test]
fn zit_xiu_reachable_parse_failed_file() {
    let repo = repo();
    let store = ::store::Store::open_writer(&::store::location::database_path(repo.root())).unwrap();
    crate::tool_index_state::mark_parse_failure(&store, "src/a.rs", 1000, &[]);
    let result = answer(&repo, answer_reachable, json!({"symbol":"src/reach.rs::unused", "format":"json"}));
    assert_eq!(result["completeness"], json!({"complete":false,"reasons":[{"kind":"not-indexed","detail":"1 file not in the index"}]}));
}

macro_rules! rows {
    ($(($test:ident, $id:expr, $file:expr, $reached:expr, $outside:expr, $callers:expr)),+ $(,)?) => {
        $(#[test] fn $test() { check_reachable($id, $file, $reached, $outside, $callers); })+
    };
}

rows!(
    (zit_xiu_reachable_rust_calls, "src/reach.rs::target", "src/reach.rs", true, false, json!([
        {"id":"src/reach.rs::caller","file":"src/reach.rs","line":2,"kind":"call"},
        {"id":"src/reach.rs::test_target","file":"src/reach.rs","line":4,"kind":"test"}
    ])),
    (zit_xiu_reachable_python_calls, "reach.py::target", "reach.py", true, false, json!([
        {"id":"reach.py::caller","file":"reach.py","line":4,"kind":"call"},
        {"id":"reach.py::test_target","file":"reach.py","line":6,"kind":"test"}
    ])),
    (zit_xiu_reachable_rust_external_member, "src/reach.rs::Foo::fmt", "src/reach.rs", true, true, json!([])),
    (zit_xiu_reachable_python_dunder, "reach.py::Foo::__str__", "reach.py", true, true, json!([])),
    (zit_xiu_reachable_rust_public_unused, "src/reach.rs::unused", "src/reach.rs", false, false, json!([])),
    (zit_xiu_reachable_python_unused, "reach.py::unused", "reach.py", false, false, json!([])),
);
