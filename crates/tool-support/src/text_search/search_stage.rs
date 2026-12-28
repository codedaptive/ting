use super::pattern::js_pattern_error;
use super::{
    flat_sparse_drops, normalize_grep_prefix, rank_paths, search_files_with, CappedHits, GrepError,
    GrepOptions, GrepTruncated, RawSearchResult,
};
use crate::folder::{sparse_hold_of, sparse_top_of, SparseHold};
use crate::handlers::focus::in_focus;
use crate::project::IndexedProject;
use ::server_core::projects::ProjectHandle;
use ::shared::git::default_vcs;
use std::collections::HashMap;

pub fn search_stage(
    project: &IndexedProject,
    pattern: &str,
    opts: &GrepOptions,
) -> Result<(RawSearchResult, HashMap<String, usize>), GrepError> {
    if !opts.fixed {
        if let Some(message) = js_pattern_error(pattern, opts.ignore_case) {
            return Err(GrepError::Pattern(message));
        }
    }
    let prefix = normalize_grep_prefix(opts.in_prefix.as_deref().unwrap_or(""));
    let scoped: Vec<_> = project
        .graph()
        .store()
        .all_files()
        .map_err(|error| GrepError::Failed(error.to_string()))?
        .into_iter()
        .map(|file| file.path)
        .filter(|path| prefix.is_empty() || in_focus(path, Some(std::slice::from_ref(&prefix))))
        .collect();
    if !prefix.is_empty() && scoped.is_empty() {
        return Err(GrepError::Scope(format!(
            "nothing indexed under \"{prefix}/\" (or any path prefix)"
        )));
    }
    let vcs = default_vcs();
    let top = sparse_top_of(&vcs, project.root());
    let flat = !project.has_base();
    let sparse = std::cell::OnceCell::new();
    let files: Vec<_> = scoped
        .into_iter()
        .filter(|path| in_focus(path, opts.focus.as_deref()))
        .filter(|path| match sparse_hold_of(&vcs, &top, path) {
            SparseHold::Held | SparseHold::Unknown => true,
            SparseHold::LeftOut(top) => {
                !(flat && *sparse.get_or_init(|| flat_sparse_drops(&vcs, &top)))
            }
        })
        .collect();
    let ranks = rank_paths(&files);
    let mut capped = CappedHits::new(ranks.clone(), opts.max_hits);
    let unreadable = search_files_with(
        &vcs,
        project.file_source(),
        project.root(),
        &files,
        pattern,
        opts,
        &mut capped,
    )?;
    let hits = capped.kept();
    let dropped = capped.total - hits.len();
    Ok((
        RawSearchResult {
            pattern: pattern.to_owned(),
            files_searched: files.len(),
            hits,
            truncated: GrepTruncated {
                files: unreadable,
                hits: dropped,
            },
        },
        ranks,
    ))
}
