use ::store::{IndexCompletion, LayerId, LayerState};

use super::state_completeness_counted;

#[test]
fn state_completeness_counted_omits_only_finished_states() {
    let detail = "the index's last build or sync did not finish, and a sync is finishing it";
    for (completion, pending, expected) in [
        (IndexCompletion::Complete, 0, None),
        (IndexCompletion::Incomplete, 0, Some(detail.to_string())),
        (IndexCompletion::Complete, 1, Some(format!("{detail}: 1 reference waits for resolution"))),
    ] {
        let state = LayerState { layer: LayerId::new("db"), recorded_revision: None, writes: 1, completion };
        assert_eq!(state_completeness_counted(&[state], pending).map(|c| c.reasons[0].detail.clone()), expected);
    }
}
