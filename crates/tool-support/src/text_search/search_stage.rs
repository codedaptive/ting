use super::pattern::js_pattern_error;
use super::GrepTruncated;
use super::{
    line_hits, line_regex, normalize_grep_prefix, rank_paths, searchable_paths, text_bytes,
    CappedHits, GrepError, GrepOptions, RawSearchResult,
};
use crate::handlers::focus::in_focus;
use crate::project::IndexedProject;
use ::graph::disk::path_within_root_in;
use ::server_core::projects::ProjectHandle;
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
    let files: Vec<_> = scoped
        .into_iter()
        .filter(|path| in_focus(path, opts.focus.as_deref()))
        .collect();
    let ranks = rank_paths(&files);
    let mut capped = CappedHits::new(ranks.clone(), opts.max_hits);
    let source = project.file_source();
    let searchable = searchable_paths(source, project.root(), &files);
    let mut unreadable = searchable.skipped;
    if !searchable.paths.is_empty() {
        let regex = line_regex(pattern, opts.fixed, opts.ignore_case)?;
        for path in &searchable.paths {
            let raw = path_within_root_in(source, project.root(), path)
                .and_then(|absolute| source.read_file(&absolute, u64::MAX).ok()?.bytes);
            match raw {
                Some(raw) => line_hits(path, &text_bytes(&raw), &regex, |hit| capped.add(hit)),
                None => unreadable += 1,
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
            truncated: GrepTruncated {
                files: unreadable,
                hits: dropped,
            },
        },
        ranks,
    ))
}
