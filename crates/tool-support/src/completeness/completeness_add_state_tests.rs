// codechi:test rit
use ::store::{IndexCompletion, LayerId, LayerState};

use super::*;

fn state(completion: IndexCompletion) -> LayerState {
    LayerState { layer: LayerId::new("/repo/.ccting/ccting.db"), recorded_revision: None, writes: 1, completion }
}

#[test]
fn add_state_without_a_count() {
    let mut judged = Completeness::default();
    judged.add_state(&[state(IndexCompletion::Incomplete)], &[]);
    assert_eq!(judged.reasons[0].detail, "the index's last build or sync did not finish, and a sync is finishing it");
}
