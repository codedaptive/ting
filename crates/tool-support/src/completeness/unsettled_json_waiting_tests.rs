// codechi:test zut
use ::store::{IndexCompletion, LayerId, LayerState};

use super::unsettled_json_waiting;

#[test]
fn unsettled_json_includes_waiting_references() {
    let state = LayerState {
        layer: LayerId::new("/repo/.ccting/ccting.db"),
        recorded_revision: None,
        writes: 1,
        completion: IndexCompletion::Incomplete,
        origin: None,
    };
    let answer = unsettled_json_waiting(&[state], 2);
    let value: serde_json::Value = serde_json::from_str(&answer).unwrap();
    assert_eq!(
        value["completeness"]["reasons"][1]["detail"],
        "the index's last build or sync did not finish in /repo, and a sync is finishing it: 2 references wait for resolution"
    );
}
