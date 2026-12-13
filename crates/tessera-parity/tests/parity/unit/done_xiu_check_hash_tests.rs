use serde_json::json;

use super::done_xiu_support::answers;
use crate::done::xiu::check_hash;

fn zut_check_hash() {
    let facts = answers(&[("hash.a1_id.src/shapes.rs", "abc123")], &[], &[]);
    for (case, file, answer, ok) in [
        ("disk hash", "src/shapes.rs", json!({"hash": "abc123"}), true),
        ("other hash", "src/shapes.rs", json!({"hash": "def456"}), false),
        ("no hash", "src/shapes.rs", json!({}), false),
        ("no fact for the file", "src/other.rs", json!({"hash": "abc123"}), false),
    ] {
        assert_eq!(check_hash(&facts, "a1_id", file, &answer).is_ok(), ok, "{case}");
    }
}

case_table! {
    zut_check_hash,
}
