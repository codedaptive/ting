// codechi:test zut
//! Tests for `stack_completion`: the fold of layer completions (server spec rules 52 and 56).

use super::stack_completion::stack_completion;
use crate::database::index_state::IndexCompletion::{Complete, Incomplete, Unrecorded};

#[test]
fn stack_completion_folds_layers() {
    let rows = [
        ("no layers", vec![], Unrecorded),
        ("one complete", vec![Complete], Complete),
        ("complete over incomplete", vec![Complete, Incomplete], Incomplete),
        ("complete over unrecorded", vec![Complete, Unrecorded], Unrecorded),
        ("unrecorded over incomplete", vec![Unrecorded, Incomplete], Incomplete),
        ("incomplete over unrecorded", vec![Incomplete, Unrecorded], Incomplete),
        ("three complete", vec![Complete, Complete, Complete], Complete),
    ];
    for (name, layers, expected) in rows {
        assert_eq!(stack_completion(layers), expected, "row: {name}");
    }
}
