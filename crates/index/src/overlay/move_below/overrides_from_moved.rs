use super::source_in_moved_path::source_in_moved_path;
use std::collections::BTreeSet;
use store::layer_file::{EdgeOverride, ReferenceOverride};

pub(crate) fn overrides_from_moved(
    edges: &[EdgeOverride],
    references: &[ReferenceOverride],
    source_file: &dyn Fn(&str) -> Option<String>,
    moved: &BTreeSet<String>,
) -> (Vec<EdgeOverride>, Vec<ReferenceOverride>) {
    let drop_source = |id: &str| source_in_moved_path(source_file(id), moved);
    (
        edges.iter().filter(|e| drop_source(&e.hidden.source)).cloned().collect(),
        references.iter().filter(|r| drop_source(&r.hidden.from_node_id)).cloned().collect(),
    )
}
