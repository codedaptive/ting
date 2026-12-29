use super::{path_read, AnswerSource, PathRead};
use crate::folder::SparseTop;
use crate::project::IndexedProject;
use ::graph::disk::path_within_root_in;
use ::server_core::projects::ProjectHandle;

pub(super) fn answer_path(
    project: &IndexedProject,
    top: &SparseTop,
    file: &str,
) -> Option<AnswerSource> {
    match path_read(project, top, file) {
        PathRead::Folder => {
            path_within_root_in(project.file_source(), project.root(), file).map(AnswerSource::Path)
        }
        PathRead::View(Some(bytes)) => Some(AnswerSource::Bytes(bytes)),
        PathRead::View(None) | PathRead::Unread(_) => None,
    }
}
