use super::{unread_with, Unread};
use crate::folder::SparseTop;
use crate::project::IndexedProject;
use ::graph::disk::path_within_root_in;
use ::server_core::projects::ProjectHandle;
use ::shared::git::default_vcs;
use std::path::PathBuf;

pub(super) fn answer_path(project: &IndexedProject, top: &SparseTop, file: &str) -> Option<PathBuf> {
    if unread_with(&default_vcs(), project.has_base(), top, file) == Some(Unread::Unknown) {
        return None;
    }
    path_within_root_in(project.file_source(), project.root(), file)
}
