// codechi:test zut
use super::{unread_id_answer, Unread};
use serde_json::json;

#[test]
fn zut_unread_id_answer() {
    let cases = [
        (
            Unread::LeftOut,
            "Ting does not index this file: it is ignored, excluded, or not in a language Ting parses.",
        ),
        (
            Unread::Unknown,
            "not read: version control did not answer whether the sparse folder holds this path",
        ),
    ];
    for (kind, reason) in cases {
        let name = format!("{kind:?}");
        assert_eq!(
            unread_id_answer("src/a.rs#alpha", "src/a.rs", kind),
            json!({"id": "src/a.rs#alpha", "file": "src/a.rs", "hash": null, "not_indexed": reason}),
            "{name}"
        );
    }
}
