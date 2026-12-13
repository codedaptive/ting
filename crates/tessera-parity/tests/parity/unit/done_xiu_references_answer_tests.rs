use serde_json::{json, Value};

use super::done_xiu_support::answers;
use crate::done::xiu::references_answer;

fn place(kind: &str, line: u64) -> Value {
    json!({"file": "src/other.rs", "line": line, "col": 7, "end_col": 13, "kind": kind, "verified": true})
}

fn zut_references_answer() {
    let both = || vec![place("definition", 5), place("use", 10)];
    let mut unverified_kind = both();
    unverified_kind[1]["kind"] = json!("call");
    let mut string_verified = both();
    string_verified[0]["verified"] = json!("true");
    let mut no_end_col = both();
    no_end_col[1].as_object_mut().map(|place| place.remove("end_col"));
    for (case, answer, ok) in [
        ("places with a file hash", json!({"places": both(), "hashes": {"src/other.rs": "HB"}}), true),
        ("references key, hash per place", json!({"references": both().into_iter().map(|mut p| { p["hash"] = json!("HB"); p }).collect::<Vec<_>>()}), true),
        ("an empty places array", json!({"places": [], "hash": "HB"}), false),
        ("no use at line 10", json!({"places": [place("definition", 5), place("use", 9)], "hash": "HB"}), false),
        ("no definition", json!({"places": [place("use", 10)], "hash": "HB"}), false),
        ("a kind the spec does not name", json!({"places": unverified_kind, "hash": "HB"}), false),
        ("verified as a string", json!({"places": string_verified, "hash": "HB"}), false),
        ("a place without end_col", json!({"places": no_end_col, "hash": "HB"}), false),
        ("no disk hash", json!({"places": both(), "hash": "OLD"}), false),
    ] {
        let set = answers(&[("hash.b1.src/other.rs", "HB")], &[("b1", &answer.to_string())], &[]);
        assert_eq!(references_answer(&set).is_ok(), ok, "{case}: {:?}", references_answer(&set));
    }
}

case_table! {
    zut_references_answer,
}
