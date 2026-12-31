use std::collections::BTreeSet;

use super::base_move_plan::BaseMovePlan;
use super::reopen_held_edges::reopen_held_edges;
use super::OverlayError;
use ::store::Store;

pub(super) fn reopen_after_move(
    handle: &Store,
    held: BTreeSet<String>,
    plan: &BaseMovePlan,
) -> Result<(), OverlayError> {
    let still_held: BTreeSet<String> = held
        .into_iter()
        .filter(|p| plan.returning.binary_search(p).is_err())
        .collect();
    let read_again: BTreeSet<String> = plan.reread.iter().cloned().collect();
    reopen_held_edges(
        &still_held,
        &read_again,
        &plan.base_changed,
        &mut |path| handle.nodes_by_file(path),
        &mut |ids| handle.edges_out_of(ids, &[]),
        &mut |ids| handle.nodes_by_ids(ids),
        &mut |keys, references| {
            let causes = keys.iter().map(|key| {
                let cause = ::store::layer_file::OverrideCause::UnpairedNode(key.target.clone());
                (key.clone(), [cause].into())
            }).collect();
            handle.replace_edges_by_key_with_references(keys, references, &causes)
        },
    )
    .map_err(OverlayError::Store)?;
    Ok(())
}
