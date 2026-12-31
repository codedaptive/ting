use super::stack_index_state::stack_index_state;
use ::index::IndexState::{Complete, Partial};
use ::store::{IndexCompletion, LayerId, LayerState};

#[test]
fn stack_index_state_only_downgrades_complete_over_an_unfinished_layer() {
    let done = IndexCompletion::Complete;
    let unfinished = IndexCompletion::Incomplete;
    for (name, top, layers, expected) in [
        ("flat", Some(Complete), vec![done], Some(Complete)),
        ("both complete", Some(Complete), vec![done, done], Some(Complete)),
        ("incomplete below", Some(Complete), vec![done, unfinished], None),
        ("unrecorded below", Some(Complete), vec![done, IndexCompletion::Unrecorded], None),
        ("only top incomplete", Some(Complete), vec![unfinished, done], Some(Complete)),
        ("partial", Some(Partial), vec![done, unfinished], Some(Partial)),
        ("unknown", None, vec![done, done], None),
        ("middle incomplete", Some(Complete), vec![done, unfinished, done], None),
    ] {
        let states: Vec<_> = layers.into_iter().enumerate().map(|(n, completion)| LayerState {
            layer: LayerId::new(format!("/repo{n}/.data/index.db")),
            recorded_revision: None,
            writes: 1,
            completion,
            origin: None,
        }).collect();
        assert_eq!(stack_index_state(top, &states), expected, "{name}");
    }
}
