//! `mention_search_options`: the text-mention search's grep options: grep's defaults with the mention hit cap.

use tool_support::text_search::GrepOptions;

/// Grep's defaults with `max_hits`.
pub fn mention_search_options(max_hits: usize) -> GrepOptions {
    GrepOptions { max_hits, ..GrepOptions::default() }
}
