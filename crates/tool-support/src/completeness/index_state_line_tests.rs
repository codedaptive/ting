// codechi:test rit
use ::store::{IndexCompletion, LayerId, LayerState};

use super::*;

fn state(revision: Option<&str>, writes: u64) -> LayerState {
    LayerState {
        layer: LayerId::new("/repo/.ccting/ccting.db"),
        recorded_revision: revision.map(str::to_string),
        writes,
        completion: IndexCompletion::Complete,
        origin: None,
    }
}

#[test]
fn the_index_lines_name_each_layers_revision_and_write_count_top_first() {
    let rows = [
        ("no layers", vec![], ""),
        ("one layer", vec![state(Some("abc123"), 4)], "Index: abc123 write 4"),
        ("no revision recorded", vec![state(None, 0)], "Index: no revision write 0"),
        ("empty revision", vec![state(Some(""), 2)], "Index: no revision write 2"),
        (
            "two layers",
            vec![state(Some("top"), 3), state(Some("base"), 7)],
            "Index: top write 3\nIndex: base write 7",
        ),
    ];
    for (name, states, expected) in rows {
        assert_eq!(index_state_line(&states), expected, "{name}");
    }
}
