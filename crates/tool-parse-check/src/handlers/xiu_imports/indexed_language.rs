use super::answer_imports::OnDisk;
use ::server_core::projects::ProjectHandle;
use ::shared::{FileRecord, Language};
use ::source_files::detect_language_with;
use ::tool_support::folder::SparseTop;
use ::tool_support::handlers::xiu::indexes_path;
use ::tool_support::project::IndexedProject;

pub(super) fn indexed_language(
    project: &IndexedProject,
    top: &SparseTop,
    (_, rel, bytes): &OnDisk,
) -> Option<(Option<FileRecord>, Language)> {
    let root = project.root();
    let files = project.file_source();
    match project.graph().store().file_by_path(rel).ok().flatten() {
        Some(record) => {
            let language = record.language;
            Some((Some(record), language))
        }
        None if !indexes_path(files, root, top, rel) => None,
        None => {
            let source = String::from_utf8_lossy(bytes);
            Some((None, detect_language_with(files, rel, Some(&source), None, Some(root))))
        }
    }
}
