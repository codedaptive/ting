use crate::{normalize_grep_prefix, rank_paths, searchable_paths, GrepOptions, GrepTruncated, RawSearchResult};
use server_core::projects::ProjectHandle;
use std::collections::HashMap;
use tool_support_focus::in_focus;
use tool_support_hits::{line_hits, line_regex, text_bytes, CappedHits, GrepError};
use tool_support_pattern::js_pattern_error;
use tool_support_project::IndexedProject;

/// Port of grep-core.ts `searchStage` with `withIndexDb`'s pattern check on an already-open project.
/// The searchable files are read from disk and searched in process, one after another; the cap
/// retains hits by their ranked order.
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
        return Err(GrepError::Scope(format!("nothing indexed under \"{prefix}/\" (or any path prefix)")));
    }
    let files: Vec<_> = scoped.into_iter().filter(|path| in_focus(path, opts.focus.as_deref())).collect();
    let ranks = rank_paths(&files);
    let mut capped = CappedHits::new(ranks.clone(), opts.max_hits);
    let searchable = searchable_paths(project.root(), &files);
    let mut unreadable = searchable.skipped;
    // With no file to search the pattern is never compiled, so none is refused.
    if !searchable.paths.is_empty() {
        let regex = line_regex(pattern, opts.fixed, opts.ignore_case)?;
        for path in &searchable.paths {
            match std::fs::read(project.root().join(path)) {
                Ok(raw) => line_hits(path, &text_bytes(&raw), &regex, |hit| capped.add(hit)),
                Err(_) => unreadable += 1,
            }
        }
    }
    let hits = capped.kept();
    let dropped = capped.total - hits.len();
    Ok((
        RawSearchResult {
            pattern: pattern.to_owned(),
            files_searched: files.len(),
            hits,
            truncated: GrepTruncated { files: unreadable, hits: dropped },
        },
        ranks,
    ))
}
