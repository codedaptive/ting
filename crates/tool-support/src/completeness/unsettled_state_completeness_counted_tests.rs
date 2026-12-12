use super::{unsettled_state_completeness_counted, ReasonKind};
use ::store::{IndexCompletion, LayerId, LayerState};

#[test]
fn unfinished_without_pending_still_follows_cut_short() {
    let state = LayerState {
        layer: LayerId::new("db"),
        recorded_revision: None,
        writes: 1,
        completion: IndexCompletion::Incomplete,
    };
    let judged = unsettled_state_completeness_counted(&[state], 0);
    assert_eq!(judged.reasons.len(), 2);
    assert_eq!(judged.reasons[0].kind, ReasonKind::CutShort);
    assert_eq!(judged.reasons[1].detail, "the index's last build or sync did not finish, and a sync is finishing it");
}
