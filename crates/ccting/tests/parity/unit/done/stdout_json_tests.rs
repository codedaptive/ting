// codechi:test zut
use serde_json::json;

use crate::done::stdout_json;

#[test]
fn zut_stdout_json() {
    for (case, lines, expected) in [
        (
            "an object over several lines",
            vec!["{", "  \"basis\": \"graph-reachability\"", "}"],
            Some(json!({"basis": "graph-reachability"})),
        ),
        ("text lines", vec!["Complete.", "Index: abc write 1"], None),
        ("an array", vec!["[1, 2]"], None),
        ("two objects on two lines", vec!["{\"a\": 1}", "{\"b\": 2}"], None),
        ("empty", vec![], None),
    ] {
        let stdout: Vec<String> = lines.into_iter().map(str::to_owned).collect();
        assert_eq!(stdout_json(&stdout), expected, "{case}");
    }
}
