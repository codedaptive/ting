use super::{key_moves::KeyMoves, keys_through_move::keys_through_move, MoveInputs, MovedPathClasses};
use crate::engine::pair_reindexed_nodes;
use std::collections::{BTreeSet, HashMap};
use store::EdgeKey;

pub(super) fn move_keys(
    inputs: &MoveInputs<'_>,
    moved: &BTreeSet<String>,
    classes: &MovedPathClasses,
    hidden: &[EdgeKey],
    held: &[EdgeKey],
) -> KeyMoves {
    let mut below_pairs = HashMap::new();
    let mut view_pairs = HashMap::new();
    let mut views_differ = BTreeSet::new();
    for path in moved {
        below_pairs.extend(pair_reindexed_nodes(
            &(inputs.nodes_below_then)(path), &(inputs.nodes_below_now)(path),
        ));
        let before = (inputs.layer_nodes_before)(path);
        let after = (inputs.layer_nodes_after)(path);
        if !classes.stay.contains(path) || before != after {
            views_differ.insert(path.clone());
            view_pairs.extend(pair_reindexed_nodes(&before, &after));
        }
    }
    keys_through_move(
        hidden, held, inputs.node_file, moved, &views_differ,
        &classes.leave, &below_pairs, &view_pairs,
    )
}
