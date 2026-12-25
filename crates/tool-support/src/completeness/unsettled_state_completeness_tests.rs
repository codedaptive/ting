// codechi:test zut
use ::store::{IndexCompletion, LayerId, LayerState};

use super::*;

fn state(completion: IndexCompletion) -> LayerState {
    LayerState {
        layer: LayerId::new("/repo/.ccting/ccting.db"),
        recorded_revision: Some("rev".to_string()),
        writes: 5,
        completion,
        origin: None,
    }
}

#[test]
fn unsettled_state_completeness_adds_incomplete_index_only_for_an_unfinished_layer() {
    let cut_short = || CompletenessReason {
        kind: ReasonKind::CutShort,
        detail: "cut short by the index changing during all 3 reads".to_string(),
    };
    let incomplete = || CompletenessReason {
        kind: ReasonKind::IncompleteIndex,
        detail: "the index's last build or sync did not finish in /repo, and a sync is finishing it".to_string(),
    };
    let rows = [
        ("no layers", vec![], vec![cut_short()]),
        ("one complete layer", vec![state(IndexCompletion::Complete)], vec![cut_short()]),
        ("one incomplete layer", vec![state(IndexCompletion::Incomplete)], vec![cut_short(), incomplete()]),
        (
            "a complete and an unrecorded layer",
            vec![state(IndexCompletion::Complete), state(IndexCompletion::Unrecorded)],
            vec![cut_short(), incomplete()],
        ),
    ];
    for (name, states, expected) in rows {
        assert_eq!(unsettled_state_completeness(&states, 0).reasons, expected, "{name}");
    }
}
