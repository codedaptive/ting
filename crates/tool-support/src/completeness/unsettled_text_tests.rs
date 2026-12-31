// codechi:test rit
use ::store::{IndexCompletion, LayerId, LayerState};

use super::*;

fn state(revision: &str, writes: u64) -> LayerState {
    LayerState {
        layer: LayerId::new("/repo/.ccting/ccting.db"),
        recorded_revision: Some(revision.to_string()),
        writes,
        completion: IndexCompletion::Complete,
        origin: None,
    }
}

fn incomplete_state(revision: &str, writes: u64) -> LayerState {
    LayerState { completion: IndexCompletion::Incomplete, ..state(revision, writes) }
}

#[test]
fn unsettled_text_is_the_cut_short_line_then_the_index_lines() {
    let rows = [
        ("no layers", vec![], "May be missing edges: cut short by the index changing during all 3 reads\n"),
        (
            "one layer",
            vec![state("rev", 5)],
            "May be missing edges: cut short by the index changing during all 3 reads\nIndex: rev write 5",
        ),
        (
            "two layers",
            vec![state("top", 3), state("base", 7)],
            "May be missing edges: cut short by the index changing during all 3 reads\nIndex: top write 3\nIndex: base write 7",
        ),
        (
            "one incomplete layer",
            vec![incomplete_state("rev", 5)],
            "May be missing edges: cut short by the index changing during all 3 reads; the index's last build or sync did not finish in /repo, and a sync is finishing it\nIndex: rev write 5",
        ),
    ];
    for (name, states, expected) in rows {
        assert_eq!(unsettled_text(&states), expected, "{name}");
    }
}
