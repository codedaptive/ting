// codechi:test rit
use ::store::{IndexCompletion, LayerId, LayerState};

use super::*;

fn state(completion: IndexCompletion) -> LayerState {
    LayerState {
        layer: LayerId::new("/repo/.ccting/ccting.db"),
        recorded_revision: None,
        writes: 0,
        completion,
    }
}

#[test]
fn state_completeness_without_a_count() {
    let judged = state_completeness(&[state(IndexCompletion::Incomplete)]).unwrap();
    assert_eq!(judged.reasons[0].detail, "the index's last build or sync did not finish, and a sync is finishing it");
}
