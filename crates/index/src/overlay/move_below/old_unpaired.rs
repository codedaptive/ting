use super::{MoveInputs, MovedPathClasses};
use std::collections::BTreeSet;
use store::{layer_file::LayerFileReads, StoreError};

pub(super) fn old_unpaired(
    layer: &dyn LayerFileReads,
    inputs: &MoveInputs<'_>,
    classes: &MovedPathClasses,
) -> Result<BTreeSet<String>, StoreError> {
    let mut ids = Vec::new();
    let mut below = BTreeSet::new();
    for path in classes.stay.union(&classes.leave) {
        ids.extend((inputs.layer_nodes_before)(path).into_iter().map(|n| n.id));
        below.extend((inputs.nodes_below_then)(path).into_iter().map(|n| n.id));
    }
    for pair in layer.pairs_of_layer_nodes(&ids.iter().map(String::as_str).collect::<Vec<_>>())? {
        below.remove(&pair.base_node_id);
    }
    Ok(below)
}
