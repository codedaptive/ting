// codechi:test zut
use serde_json::json;

use crate::done::overlay::unread_in_time;

#[test]
fn zut_unread_in_time() {
    for (case, names, expected) in [
        ("absent", [None, None], vec![]),
        ("one side", [None, Some(json!(["a"]))], vec!["a"]),
        (
            "sorted union",
            [Some(json!(["c", "a"])), Some(json!(["a", "b"]))],
            vec!["a", "b", "c"],
        ),
        (
            "ignore non-strings and non-arrays",
            [Some(json!([1, "a", null])), Some(json!("b"))],
            vec!["a"],
        ),
    ] {
        let got = unread_in_time(names.each_ref().map(Option::as_ref));
        assert_eq!(got.into_iter().collect::<Vec<_>>(), expected, "{case}");
    }
}
