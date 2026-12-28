// codechi:test zut
use serde_json::json;

use crate::done::overlay::null_paths;

#[test]
fn zut_null_paths() {
    for (case, ting, reference, expected) in [
        (
            "nested reference null",
            json!({"index":{"state":"complete"}}),
            json!({"index":{"state":null}}),
            vec![vec!["index", "state"]],
        ),
        ("ting null", json!({"n":null}), json!({"n":1}), vec![]),
        ("reference only", json!({}), json!({"n":null}), vec![]),
        (
            "array element",
            json!({"languages":[{"files":3}]}),
            json!({"languages":[{"files":null}]}),
            vec![vec!["languages", "0", "files"]],
        ),
        ("extra element", json!([1]), json!([1, null]), vec![]),
    ] {
        assert_eq!(null_paths(&ting, &reference), expected, "{case}");
    }
}
