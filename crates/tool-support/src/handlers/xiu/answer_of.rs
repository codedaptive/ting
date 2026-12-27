use super::{bytes_hash, file_stale, symbol_answer_of, SymbolAnswer};
use crate::project::IndexedProject;
use ::graph::disk::path_within_root_in;
use ::server_core::projects::ProjectHandle;
use ::shared::Node;

pub fn answer_of(project: &IndexedProject, node: &Node, with_source: bool) -> Option<SymbolAnswer> {
    let files = project.file_source();
    let path = path_within_root_in(files, project.root(), &node.file_path)?;
    let bytes = files.read_file(&path, u64::MAX).ok()?.bytes?;
    let fresh = !file_stale(project, &node.file_path, &path);
    Some(symbol_answer_of(node, fresh.then_some(bytes.as_slice()), &bytes_hash(&bytes), with_source))
}
