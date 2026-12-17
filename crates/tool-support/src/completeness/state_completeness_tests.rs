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
fn state_completeness_holds_incomplete_index_alone_when_a_layer_is_not_complete() {
    let incomplete = || {
        Some(vec![CompletenessReason {
            kind: ReasonKind::IncompleteIndex,
            detail: "the index's last build or sync did not finish".to_string(),
        }])
    };
    let rows = [
        ("no layers", vec![], None),
        ("every layer complete", vec![state(IndexCompletion::Complete), state(IndexCompletion::Complete)], None),
        ("one unrecorded layer", vec![state(IndexCompletion::Unrecorded)], incomplete()),
        ("one incomplete layer", vec![state(IndexCompletion::Incomplete)], incomplete()),
        (
            "two unfinished layers give one reason",
            vec![state(IndexCompletion::Complete), state(IndexCompletion::Incomplete), state(IndexCompletion::Unrecorded)],
            incomplete(),
        ),
    ];
    for (name, states, expected) in rows {
        assert_eq!(state_completeness(&states).map(|judged| judged.reasons), expected, "{name}");
    }
}
