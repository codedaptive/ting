//! `search_hits`: indexed-text search's answer as the text-mention check reads it (fork index.ts `io.search`).

use tool_orphans_model::{SearchHits, TextHit};
use tool_support::text_search::RawSearchResult;

/// Each hit's path, line and text; `truncated` when the search dropped any hit past its cap; `unread` the indexed
/// files it could not read.
pub fn search_hits(raw: RawSearchResult) -> SearchHits {
    SearchHits {
        hits: raw.hits.into_iter().map(|hit| TextHit { path: hit.path, line: hit.line, text: hit.text }).collect(),
        truncated: raw.truncated.hits > 0,
        unread: raw.truncated.files,
    }
}
