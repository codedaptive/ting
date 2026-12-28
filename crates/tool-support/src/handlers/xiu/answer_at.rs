use super::{bytes_hash, file_stale_with, symbol_answer_of, SymbolAnswer};
use crate::folder::SparseTop;
use crate::project::IndexedProject;
use ::shared::Node;
use std::path::Path;

pub(super) fn answer_at(
    project: &IndexedProject,
    top: &SparseTop,
    node: &Node,
    path: &Path,
    with_source: bool,
) -> Option<SymbolAnswer> {
    let bytes = project.file_source().read_file(path, u64::MAX).ok()?.bytes?;
    let fresh = !file_stale_with(project, top, &node.file_path, path);
    Some(symbol_answer_of(node, fresh.then_some(bytes.as_slice()), &bytes_hash(&bytes), with_source))
}
