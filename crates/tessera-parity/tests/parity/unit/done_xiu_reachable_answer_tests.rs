use serde_json::json;

use super::done_xiu_support::answers;
use crate::done::xiu::reachable_answer;

fn zut_reachable_answer() {
    let wrap = json!({"id": "src/other.rs::wrap", "file": "src/other.rs", "line": 10, "kind": "call", "hash": "HO"});
    let at = |line: u64| json!({"id": "src/other.rs::wrap", "file": "src/other.rs", "line": line, "kind": "call", "hash": "HO"});
    for (case, answer, ok) in [
        ("reached by wrap", json!({"reached": true, "by": [wrap.clone()], "from_outside": false}), true),
        ("hash at the top", json!({"reached": true, "by": [at(10)], "from_outside": false, "hashes": {"src/other.rs": "HO"}}), true),
        ("reached:true with empty by", json!({"reached": true, "by": [], "from_outside": false, "hash": "HO"}), false),
        ("not reached", json!({"reached": false, "by": [wrap.clone()], "from_outside": false}), false),
        ("by at the definition line", json!({"reached": true, "by": [at(9)], "from_outside": false}), false),
        ("a reference, not a call", json!({"reached": true, "by": [{"id": "src/other.rs::wrap", "file": "src/other.rs", "line": 10, "kind": "reference", "hash": "HO"}], "from_outside": false}), false),
        ("from outside", json!({"reached": true, "by": [wrap.clone()], "from_outside": true}), false),
        ("from_outside missing", json!({"reached": true, "by": [wrap]}), false),
        ("without the disk hash", json!({"reached": true, "by": [{"id": "src/other.rs::wrap", "file": "src/other.rs", "line": 10, "kind": "call", "hash": "OLD"}], "from_outside": false}), false),
    ] {
        let set = answers(&[("hash.b2.src/other.rs", "HO")], &[("b2", &answer.to_string())], &[]);
        assert_eq!(reachable_answer(&set).is_ok(), ok, "{case}");
    }
}

case_table! {
    zut_reachable_answer,
}
