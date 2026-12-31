use super::mark_head_stale::mark_head_stale;

#[test]
fn zut_mark_head_stale_preserves_the_answer_and_its_index_block() {
    for (input, expected) in [
        (
            r#"{
  "count": 2,
  "indexState": [],
  "next": 3
}"#,
            r#"{
  "count": 2,
  "completeness": {
    "complete": false,
    "reasons": [
      {
        "kind": "stale",
        "detail": "behind HEAD"
      }
    ]
  },
  "indexState": [],
  "next": 3
}"#,
        ),
        (
            r#"{"completeness":{"complete":true,"reasons":[{"kind":"name-only","detail":"3 edges"},{"kind":"cut-short","detail":"limit"}]}}"#,
            r#"{"completeness":{"complete":false,"reasons":[{"kind":"name-only","detail":"3 edges"},{"kind":"stale","detail":"behind HEAD"},{"kind":"cut-short","detail":"limit"}]}}"#,
        ),
        (
            r#"{"count":0}"#,
            r#"{"count":0,"completeness":{"complete":false,"reasons":[{"kind":"stale","detail":"behind HEAD"}]}}"#,
        ),
        (
            "{}\nIndex: abc write 2\n",
            "{\"completeness\":{\"complete\":false,\"reasons\":[{\"kind\":\"stale\",\"detail\":\"behind HEAD\"}]}}\nIndex: abc write 2\n",
        ),
        (
            "Answer\nComplete.\nIndex: abc write 2\n",
            "Answer\nMay be missing edges: behind HEAD\nIndex: abc write 2\n",
        ),
        (
            "May be missing edges: 3 edges bound by name only\nIndex: abc write 2",
            "May be missing edges: 3 edges bound by name only; behind HEAD\nIndex: abc write 2",
        ),
        (
            "Index: abc write 2\n",
            "May be missing edges: behind HEAD\nIndex: abc write 2\n",
        ),
        ("Answer", "Answer\nMay be missing edges: behind HEAD"),
        ("Answer\nComplete.\n", "Answer\nMay be missing edges: behind HEAD\n"),
        ("{not JSON}", "{not JSON}\nMay be missing edges: behind HEAD"),
    ] {
        let mut text = input.to_owned();
        mark_head_stale(&mut text, "behind HEAD");
        assert_eq!(text, expected, "{input}");
    }
}
