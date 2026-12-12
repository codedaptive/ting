use super::unsettled_json_counted;
use ::store::{IndexCompletion, LayerId, LayerState};
use serde_json::{json, Value};

#[test]
fn pending_and_unfinished_give_one_reason_after_cut_short() {
    let state = LayerState {
        layer: LayerId::new("/repo/.ccting/ccting.db"),
        recorded_revision: Some("pin".into()),
        writes: 4,
        completion: IndexCompletion::Incomplete,
    };
    let value: Value = serde_json::from_str(&unsettled_json_counted(&[state], 1)).unwrap();
    assert_eq!(value, json!({
        "completeness": {"complete": false, "reasons": [
            {"kind": "cut-short", "detail": "cut short by the index changing during all 3 reads"},
            {"kind": "incomplete-index", "detail": concat!(
                "the index's last build or sync did not finish, and a sync is finishing it: ",
                "1 reference waits for resolution"
            )}
        ]},
        "indexState": [{"folder": "/repo", "revision": "pin", "writes": 4}]
    }));
}
