use ::graph_data::{IndexCompletion, LayerId, LayerState};

use tool_support_completeness::*;

fn state(completion: IndexCompletion) -> LayerState {
    LayerState { layer: LayerId::new("/repo/.ccting/ccting.db"), recorded_revision: None, writes: 1, completion }
}

fn reason(kind: ReasonKind, detail: &str) -> CompletenessReason {
    CompletenessReason { kind, detail: detail.to_string() }
}

#[test]
fn add_state_adds_incomplete_index_for_an_unfinished_layer_and_stale_for_differing_files() {
    let unfinished = "the index's last build or sync did not finish";
    let rows = [
        ("complete, nothing stale", vec![], vec![IndexCompletion::Complete], vec![], vec![]),
        (
            "incomplete layer",
            vec![],
            vec![IndexCompletion::Incomplete],
            vec![],
            vec![reason(ReasonKind::IncompleteIndex, unfinished)],
        ),
        (
            "unrecorded layer under a complete one, two stale files",
            vec![],
            vec![IndexCompletion::Complete, IndexCompletion::Unrecorded],
            vec!["src/a.rs", "src/b.rs"],
            vec![
                reason(ReasonKind::IncompleteIndex, unfinished),
                reason(ReasonKind::Stale, "2 files differ on disk from the index: src/a.rs, src/b.rs"),
            ],
        ),
        (
            "one stale file after an earlier reason",
            vec![reason(ReasonKind::CutShort, "cut short by depth 2")],
            vec![IndexCompletion::Complete],
            vec!["src/a.rs"],
            vec![
                reason(ReasonKind::CutShort, "cut short by depth 2"),
                reason(ReasonKind::Stale, "1 file differs on disk from the index: src/a.rs"),
            ],
        ),
    ];
    for (name, before, completions, stale, expected) in rows {
        let states: Vec<LayerState> = completions.into_iter().map(state).collect();
        let stale: Vec<String> = stale.into_iter().map(str::to_string).collect();
        let mut judged = Completeness { reasons: before };
        judged.add_state(&states, &stale);
        assert_eq!(judged.reasons, expected, "{name}");
    }
}
