// codechi:test zut
use ::store::{IndexCompletion, LayerId, LayerState};

use super::*;

fn state(completion: IndexCompletion) -> LayerState {
    state_at("/repo/.ccting/ccting.db", completion)
}

fn state_at(path: &str, completion: IndexCompletion) -> LayerState {
    LayerState {
        layer: LayerId::new(path),
        recorded_revision: None,
        writes: 0,
        completion,
        origin: None,
    }
}

#[test]
fn state_completeness_waiting_holds_incomplete_index_alone_when_a_layer_is_not_complete() {
    let incomplete = |detail: &str| {
        Some(vec![CompletenessReason {
            kind: ReasonKind::IncompleteIndex,
            detail: detail.to_string(),
        }])
    };
    let rows = [
        ("no layers", 0, vec![], None),
        ("every layer complete", 2, vec![state(IndexCompletion::Complete), state(IndexCompletion::Complete)], None),
        ("one unrecorded layer", 0, vec![state(IndexCompletion::Unrecorded)], incomplete("the index's last build or sync did not finish in /repo, and a sync is finishing it")),
        ("one incomplete layer", 2, vec![state(IndexCompletion::Incomplete)], incomplete("the index's last build or sync did not finish in /repo, and a sync is finishing it: 2 references wait for resolution")),
        (
            "unfinished layers at distinct paths",
            2,
            vec![state_at("/top/.ccting/ccting.db", IndexCompletion::Incomplete), state_at("/base/.ccting/ccting.db", IndexCompletion::Unrecorded)],
            incomplete("the index's last build or sync did not finish in /top, /base, and a sync is finishing it: 2 references wait for resolution"),
        ),
        (
            "two unfinished layers give one reason",
            2,
            vec![state(IndexCompletion::Complete), state(IndexCompletion::Incomplete), state(IndexCompletion::Unrecorded)],
            incomplete("the index's last build or sync did not finish in /repo, /repo, and a sync is finishing it: 2 references wait for resolution"),
        ),
    ];
    for (name, waiting, states, expected) in rows {
        assert_eq!(state_completeness_waiting(&states, waiting).map(|judged| judged.reasons), expected, "{name}");
    }
}
