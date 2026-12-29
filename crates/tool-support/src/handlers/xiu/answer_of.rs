use super::{answer_at, answer_path, SymbolAnswer};
use crate::folder::SparseTop;
use crate::project::IndexedProject;
use ::shared::Node;

pub fn answer_of(
    project: &IndexedProject,
    top: &SparseTop,
    node: &Node,
    with_source: bool,
) -> Option<SymbolAnswer> {
    answer_at(
        project,
        top,
        node,
        &answer_path(project, top, &node.file_path)?,
        with_source,
    )
}
