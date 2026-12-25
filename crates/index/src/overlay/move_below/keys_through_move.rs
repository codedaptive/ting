use super::key_moves::KeyMoves;
use super::source_in_moved_path::source_in_moved_path;
use std::collections::{BTreeSet, HashMap};
use store::EdgeKey;

pub(crate) fn keys_through_move(
    hidden: &[EdgeKey],
    held: &[EdgeKey],
    node_file: &dyn Fn(&str) -> Option<String>,
    moved: &BTreeSet<String>,
    views_differ: &BTreeSet<String>,
    leaving: &BTreeSet<String>,
    below_pairs: &HashMap<String, String>,
    view_pairs: &HashMap<String, String>,
) -> KeyMoves {
    let in_paths = |id: &str, paths: &BTreeSet<String>| {
        node_file(id).is_some_and(|path| paths.contains(&path))
    };
    let mut moves = KeyMoves::default();
    retarget(
        hidden.iter().filter(|key| {
            !source_in_moved_path(node_file(&key.source), moved) && in_paths(&key.target, moved)
        }),
        below_pairs,
        &mut moves.moved_hidden,
        &mut moves.dropped_overrides,
    );
    retarget(
        held.iter().filter(|key| !in_paths(&key.source, leaving) && in_paths(&key.target, views_differ)),
        view_pairs,
        &mut moves.moved_held,
        &mut moves.back_to_reference,
    );
    moves
}

fn retarget<'a>(
    keys: impl Iterator<Item = &'a EdgeKey>,
    pairs: &HashMap<String, String>,
    moved: &mut Vec<(EdgeKey, EdgeKey)>,
    unpaired: &mut Vec<EdgeKey>,
) {
    let mut keys: Vec<_> = keys.collect();
    keys.sort_unstable_by_key(|key| (&key.source, &key.target, key.kind.as_str(), key.line, key.col));
    for key in keys {
        match pairs.get(&key.target) {
            Some(target) => moved.push((key.clone(), EdgeKey { target: target.clone(), ..key.clone() })),
            None => unpaired.push(key.clone()),
        }
    }
}
