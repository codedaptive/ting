// codechi:test rit
use super::xiu_files_text::xiu_files_text;
use serde_json::json;

#[test]
fn zut_xiu_files_text() {
    let rows = [
        (json!({"id": "a.rs::x"}), "", vec![]),
        (json!({"files": []}), "", vec![]),
        (
            json!({"files": [
                {"file": "src/b.rs", "hash": "beef", "stale": true},
                {"file": "src/a.rs", "hash": null, "stale": false},
                {"file": "src/c.rs", "hash": "cafe", "stale": true}
            ]}),
            "Files:\n  src/b.rs  hash beef\n  src/a.rs  hash none\n  src/c.rs  hash cafe\n",
            vec!["src/b.rs", "src/c.rs"],
        ),
    ];
    for (answer, text, stale) in rows {
        let want = (text.to_string(), stale.into_iter().map(String::from).collect::<Vec<_>>());
        assert_eq!(xiu_files_text(&answer), want, "{answer}");
    }
}
