use ::store::{IndexCompletion, LayerId, LayerState};

use super::{Completeness, ReasonKind};

#[test]
fn add_state_counted_keeps_stale_after_incomplete_index() {
    let stale = (ReasonKind::Stale, "1 file differs on disk from the index: a.rs");
    let detail = "the index's last build or sync did not finish, and a sync is finishing it";
    for (completion, pending, expected) in [
        (IndexCompletion::Complete, 0, vec![stale]),
        (IndexCompletion::Unrecorded, 0, vec![(ReasonKind::IncompleteIndex, detail), stale]),
    ] {
        let state = LayerState { layer: LayerId::new("db"), recorded_revision: None, writes: 1, completion };
        let mut judged = Completeness::default();
        judged.add_state_counted(&[state], &["a.rs".into()], pending);
        assert_eq!(judged.reasons.iter().map(|r| (r.kind, r.detail.as_str())).collect::<Vec<_>>(), expected);
    }
}
