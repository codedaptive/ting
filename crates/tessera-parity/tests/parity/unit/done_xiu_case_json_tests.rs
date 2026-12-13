use serde_json::json;

use super::done_xiu_support::answers;
use crate::done::xiu::case_json;

fn zut_case_json() {
    let mut set = answers(&[], &[("object", r#"{"id":"x"}"#), ("sentence", "no builder is running")], &[]);
    set.calls.insert("error".into(), r#"{"content":[{"type":"text","text":"boom"}],"isError":true}"#.into());
    for (case, want) in [
        ("object", Ok(json!({"id": "x"}))),
        ("sentence", Err("no builder is running".to_string())),
        ("error", Err("isError: boom".to_string())),
        ("absent", Err("no answer for absent".to_string())),
    ] {
        assert_eq!(case_json(&set, case), want, "{case}");
    }
}

case_table! {
    zut_case_json,
}
