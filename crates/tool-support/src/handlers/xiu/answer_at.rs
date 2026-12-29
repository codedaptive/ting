use super::AnswerSource;
use super::{bytes_hash, file_stale, symbol_answer_of, SymbolAnswer};
use crate::folder::SparseTop;
use crate::project::IndexedProject;
use ::shared::Node;

pub(super) fn answer_at(
    project: &IndexedProject,
    top: &SparseTop,
    node: &Node,
    path: &AnswerSource,
    with_source: bool,
) -> Option<SymbolAnswer> {
    let read;
    let (bytes, fresh) = match path {
        AnswerSource::Path(path) => {
            read = project.file_source().read_file(path, u64::MAX).ok()?.bytes?;
            (&read, !file_stale(project, top, &node.file_path, path))
        }
        AnswerSource::Bytes(bytes) => (bytes, true),
    };
    Some(symbol_answer_of(
        node,
        fresh.then_some(bytes.as_slice()),
        &bytes_hash(bytes),
        with_source,
    ))
}
