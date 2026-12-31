// codechi:test zut
use ::store::{IndexCompletion, LayerId, LayerState};

use super::*;

fn state(path: &str, completion: IndexCompletion) -> LayerState {
    LayerState { layer: LayerId::new(path), recorded_revision: None, writes: 1, completion, origin: None }
}

fn reason(kind: ReasonKind, detail: &str) -> CompletenessReason {
    CompletenessReason { kind, detail: detail.to_string() }
}

#[test]
fn add_state_waiting_adds_incomplete_index_for_an_unfinished_layer_and_stale_for_differing_files() {
    let repo = "/repo/.ccting/ccting.db";
    let unfinished = "the index's last build or sync did not finish in /repo, and a sync is finishing it";
    let rows = [
        ("complete, nothing stale", 2, vec![], vec![state(repo, IndexCompletion::Complete)], vec![], vec![]),
        (
            "incomplete layer",
            0,
            vec![],
            vec![state(repo, IndexCompletion::Incomplete)],
            vec![],
            vec![reason(ReasonKind::IncompleteIndex, unfinished)],
        ),
        (
            "only the unfinished base is named",
            0,
            vec![],
            vec![
                state("/top/.ccting/ccting.db", IndexCompletion::Complete),
                state("/base/.ccting/ccting.db", IndexCompletion::Incomplete),
            ],
            vec![],
            vec![reason(ReasonKind::IncompleteIndex, "the index's last build or sync did not finish in /base, and a sync is finishing it")],
        ),
        (
            "unrecorded layer under a complete one, two stale files",
            2,
            vec![],
            vec![state(repo, IndexCompletion::Complete), state(repo, IndexCompletion::Unrecorded)],
            vec!["src/a.rs", "src/b.rs"],
            vec![
                reason(ReasonKind::IncompleteIndex, "the index's last build or sync did not finish in /repo, and a sync is finishing it: 2 references wait for resolution"),
                reason(ReasonKind::Stale, "2 files differ on disk from the index: src/a.rs, src/b.rs"),
            ],
        ),
        (
            "one stale file after an earlier reason",
            0,
            vec![reason(ReasonKind::CutShort, "cut short by depth 2")],
            vec![state(repo, IndexCompletion::Complete)],
            vec!["src/a.rs"],
            vec![
                reason(ReasonKind::CutShort, "cut short by depth 2"),
                reason(ReasonKind::Stale, "1 file differs on disk from the index: src/a.rs"),
            ],
        ),
    ];
    for (name, waiting, before, states, stale, expected) in rows {
        let stale: Vec<String> = stale.into_iter().map(str::to_string).collect();
        let mut judged = Completeness { reasons: before, data_files: 0 };
        judged.add_state_waiting(&states, &stale, waiting);
        assert_eq!(judged.reasons, expected, "{name}");
    }
}
