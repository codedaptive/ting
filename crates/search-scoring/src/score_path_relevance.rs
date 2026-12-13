//! `score_path_relevance`: the fork's `scorePathRelevance` (query-utils.ts:298-336) in one call.

use std::collections::HashSet;

use crate::PathRelevanceQuery;

/// How well `file_path` matches `query` (see `PathRelevanceQuery::new` and `score`). A caller scoring many paths
/// against one query prepares a `PathRelevanceQuery` once instead.
pub fn score_path_relevance(
    file_path: &str,
    query: &str,
    project_name_tokens: Option<&HashSet<String>>,
    deprioritized: bool,
) -> i32 {
    PathRelevanceQuery::new(query, project_name_tokens).score(file_path, deprioritized)
}
