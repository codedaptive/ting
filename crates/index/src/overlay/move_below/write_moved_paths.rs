use super::{
    causes_that_left::causes_that_left, old_unpaired::old_unpaired, path_writes::PathWrites,
    plan_path_writes::plan_path_writes, recount_search_totals::recount_search_totals,
    replace_paths::replace_paths, MoveInputs, MovedPathClasses, SourcedEdge,
};
use std::collections::BTreeSet;
use store::layer_file::{LayerFileReads, LayerFileWrites, OverrideCause};
use store::StoreError;

type Changes = (PathWrites, Vec<OverrideCause>, Vec<SourcedEdge>);

pub(super) fn write_moved_paths(
    layer: &dyn LayerFileReads,
    writes: &dyn LayerFileWrites,
    inputs: &MoveInputs<'_>,
    classes: &MovedPathClasses,
    held_before: &BTreeSet<String>,
) -> Result<Changes, StoreError> {
    let path_writes = plan_path_writes(
        &classes.enter, &classes.stay, inputs.own_blob,
        inputs.layer_nodes_after, inputs.nodes_below_now,
    );
    let causes_left = causes_that_left(
        inputs.layer_delta_before, inputs.layer_delta_after, inputs.config_files_before,
        inputs.config_files_after, &old_unpaired(layer, inputs, classes)?,
        &path_writes.unpaired_below.iter().cloned().collect(),
    );
    replace_paths(writes, inputs, classes, &path_writes)?;
    let unpaired_incoming = if path_writes.unpaired_below.is_empty() {
        Vec::new()
    } else {
        (inputs.edges_below_now_into)(&path_writes.unpaired_below)?
            .into_iter()
            .filter(|row| !classes.enter.contains(&row.file)
                && (!held_before.contains(&row.file) || classes.leave.contains(&row.file)))
            .collect()
    };
    if !path_writes.pairs.is_empty() || !classes.leave.is_empty() {
        let held_after = held_before.difference(&classes.leave).chain(&classes.enter);
        writes.write_search_totals(&recount_search_totals(
            held_after, inputs.layer_nodes_after, inputs.nodes_below_now,
        ))?;
    }
    if !causes_left.is_empty() {
        writes.drop_override_causes(&causes_left)?;
    }
    Ok((path_writes, causes_left, unpaired_incoming))
}
