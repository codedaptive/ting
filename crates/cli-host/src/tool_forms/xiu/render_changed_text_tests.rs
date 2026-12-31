// codechi:test zut
use super::render_changed_text::render_changed_text;
use serde_json::json;

#[test]
fn zut_render_changed_text() {
    let rows = [
        (
            json!({"accepted": ["src/a.ts", "src/b.ts"], "refused": [], "changed": 1}),
            "Accepted: src/a.ts\nAccepted: src/b.ts\nChanged: 1\n",
        ),
        (
            json!({"accepted": ["src/a.ts"],
                   "refused": [{"path": "notes.txt", "reason": "Ting does not index this kind of file."}],
                   "changed": 0}),
            "Accepted: src/a.ts\nRefused: notes.txt: Ting does not index this kind of file.\nChanged: 0\n",
        ),
        (
            json!({"accepted": [], "refused": [{"path": "a", "reason": "r1"}, {"path": "b", "reason": "r2"}], "changed": 0,
                   "indexState": [{"revision": "r9", "writes": 5}]}),
            "Refused: a: r1\nRefused: b: r2\nChanged: 0\nIndex: r9 write 5\n",
        ),
    ];
    for (answer, want) in rows {
        assert_eq!(render_changed_text(&answer), want, "{answer}");
    }
}
