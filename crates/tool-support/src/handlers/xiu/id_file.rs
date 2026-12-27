use super::{root_relative, SymbolId};
use crate::project::IndexedProject;
use ::graph::disk::path_within_root_in;
use ::server_core::projects::ProjectHandle;
use std::path::PathBuf;

pub fn id_file(project: &IndexedProject, query: &str) -> Option<(SymbolId, Option<PathBuf>)> {
    let id = SymbolId::parse(query)?;
    let files = project.file_source();
    let root = project.root();
    let path = path_within_root_in(files, root, &id.file);
    if matches!(project.graph().store().file_by_path(&id.file), Ok(Some(_))) {
        return Some((id, path));
    }
    let path = path?;
    let real_root = files.canonicalize(root).ok()?;
    (root_relative(&real_root, &path).as_deref() == Some(id.file.as_str())).then_some((id, Some(path)))
}
