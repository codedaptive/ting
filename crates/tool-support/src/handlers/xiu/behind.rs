use super::{file_stale, SymbolId};
use crate::folder::SparseTop;
use crate::project::IndexedProject;
use ::graph::disk::path_within_root_in;
use ::server_core::projects::ProjectHandle;
use ::shared::Node;
use std::path::PathBuf;

pub fn behind(
    project: &IndexedProject,
    top: &SparseTop,
    nodes: &[Node],
    id_file: Option<&(SymbolId, Option<PathBuf>)>,
) -> bool {
    let gone_or_stale = |rel: &str, path: Option<&PathBuf>| {
        match path {
            Some(path) => file_stale(project, top, rel, path),
            None => file_stale(project, top, rel, &project.root().join(rel)),
        }
    };
    nodes.iter().any(|node| {
        gone_or_stale(
            &node.file_path,
            path_within_root_in(project.file_source(), project.root(), &node.file_path).as_ref(),
        )
    }) || id_file.is_some_and(|(id, path)| gone_or_stale(&id.file, path.as_ref()))
}
