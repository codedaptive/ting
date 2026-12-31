// codechi:test zut
use ::store::{IndexCompletion, LayerId, LayerState};

use super::unsettled_text_waiting;

#[test]
fn unsettled_text_includes_waiting_references() {
    let state = LayerState {
        layer: LayerId::new("/repo/.ccting/ccting.db"),
        recorded_revision: None,
        writes: 1,
        completion: IndexCompletion::Incomplete,
        origin: None,
    };
    let answer = unsettled_text_waiting(&[state], 2);
    assert_eq!(answer, "May be missing edges: cut short by the index changing during all 3 reads; the index's last build or sync did not finish in /repo, and a sync is finishing it: 2 references wait for resolution\nIndex: no revision write 1");
}
