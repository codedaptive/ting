use std::collections::BTreeSet;

use super::super::move_below::SourcedEdge;

pub(super) fn reference_names(edges: &[SourcedEdge]) -> BTreeSet<String> {
    edges
        .iter()
        .filter_map(|row| row.edge.metadata.as_ref()?.get("refName")?.as_str().map(str::to_string))
        .collect()
}
