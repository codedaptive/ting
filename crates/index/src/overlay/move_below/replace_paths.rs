use super::{path_writes::PathWrites, MoveInputs, MovedPathClasses};
use store::layer_file::{HeldPath, LayerFileWrites};
use store::StoreError;

pub(super) fn replace_paths(
    writes: &dyn LayerFileWrites,
    inputs: &MoveInputs<'_>,
    classes: &MovedPathClasses,
    plan: &PathWrites,
) -> Result<(), StoreError> {
    let mut held = plan.held.clone();
    let mut tombstones: Vec<_> = plan.tombstones.iter().map(String::as_str).collect();
    for path in &classes.stay {
        match (inputs.own_blob)(path) {
            Some(blob) => held.push(HeldPath { path: path.clone(), blob_id: Some(blob) }),
            None => tombstones.push(path),
        }
    }
    let paths: Vec<_> = plan.pairs.keys().chain(&classes.leave).map(String::as_str).collect();
    writes.replace_held_paths(&paths, &held, &tombstones)?;
    for (path, pairs) in &plan.pairs {
        writes.replace_node_pairs(path, pairs)?;
    }
    Ok(())
}
