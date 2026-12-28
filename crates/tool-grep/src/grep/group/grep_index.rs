use super::{assign_ids::assign_ids, group_hits::group_hits, saved_for::saved_for};
use ::server_core::projects::ProjectHandle;
use crate::grep::fresh::check_paths;
use crate::grep::result::GrepResult;
use ::tool_support::folder::{sparse_hold_of, sparse_top_of, SparseHold};
use ::tool_support::text_search::search_stage;
use ::tool_support::text_search::GrepError;
use ::tool_support::text_search::GrepOptions;
use ::tool_support::project::IndexedProject;

pub fn grep_index(
    project: &IndexedProject,
    pattern: &str,
    opts: &GrepOptions,
) -> Result<GrepResult, GrepError> {
    let (raw, ranks) = search_stage(project, pattern, opts)?;
    let store = project.graph().store();
    let vcs = ::shared::git::default_vcs();
    let sparse = std::cell::OnceCell::new();
    let held = |rel: &str| {
        let top = sparse.get_or_init(|| sparse_top_of(&vcs, project.root()));
        matches!(sparse_hold_of(&vcs, top, rel), SparseHold::Held)
    };
    let checks = check_paths(store, project.file_source(), project.root(), &raw.hits, &held)?;
    let mut groups = group_hits(store, &raw.hits, opts.strict, &checks)
        .map_err(|error| GrepError::Failed(error.to_string()))?;
    groups.sort_by(|a, b| {
        b.in_degree.cmp(&a.in_degree).then_with(|| {
            ranks
                .get(&a.path)
                .unwrap_or(&0)
                .cmp(ranks.get(&b.path).unwrap_or(&0))
        })
    });
    assign_ids(&mut groups);
    let saved = saved_for(store, &groups).map_err(|error| GrepError::Failed(error.to_string()))?;
    Ok(GrepResult {
        pattern: pattern.to_owned(),
        files_searched: raw.files_searched,
        total_hits: raw.hits.len(),
        groups,
        truncated: raw.truncated,
        saved,
        strict: opts.strict,
    })
}
