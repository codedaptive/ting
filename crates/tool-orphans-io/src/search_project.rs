//! `search_project`: the text-mention search over a project's indexed files (fork index.ts `io.search`).

use super::{mention_search_options, search_hits};
use tool_orphans_model::SearchHits;
use tool_support::project::IndexedProject;
use tool_support::text_search::search_index_text;

/// grep's search stage (`search_index_text`, no per-hit symbol attribution) for `pattern` over exactly the indexed
/// files, keeping at most `max_hits` hits; `Err` with grep's message when the search could not run.
pub fn search_project(project: &IndexedProject, pattern: &str, max_hits: usize) -> Result<SearchHits, String> {
    search_index_text(project, pattern, &mention_search_options(max_hits))
        .map(search_hits)
        .map_err(|err| err.to_string())
}
