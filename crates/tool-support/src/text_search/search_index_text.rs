use super::{search_stage, GrepError, GrepOptions, RawSearchResult};
use crate::folder::sparse_top_of;
use crate::project::IndexedProject;
use ::server_core::projects::ProjectHandle;
use ::shared::git::default_vcs;

pub fn search_index_text(
    project: &IndexedProject,
    pattern: &str,
    opts: &GrepOptions,
) -> Result<RawSearchResult, GrepError> {
    let top = sparse_top_of(&default_vcs(), project.root());
    let (raw, _) = search_stage(project, &top, pattern, opts)?;
    Ok(raw)
}
