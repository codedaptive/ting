use ::store::{IndexCompletion, LayerId, LayerState};

use super::state_completeness_counted;

#[test]
fn complete_state_with_one_pending_reference_is_not_omitted() {
    let state = LayerState {
        layer: LayerId::new("db"),
        recorded_revision: None,
        writes: 1,
        completion: IndexCompletion::Complete,
    };
    assert_eq!(
        state_completeness_counted(&[state], 1).unwrap().reasons[0].detail,
        concat!("the index's last build or sync did not finish, and a sync is finishing it: ",
            "1 reference waits for resolution")
    );
}
