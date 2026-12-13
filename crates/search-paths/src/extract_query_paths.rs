//! `extract_query_paths`: the fork's `extractQueryPaths` (query-paths.ts).

use std::collections::{HashMap, HashSet};

use super::kebab_pass::kebab_pass;
use super::line_anchor_pass::line_anchor_pass;
use super::lower_path_index::LowerPathIndex;
use super::path_pass::path_pass;
use super::pin_state::PinState;
use crate::QueryPathExtraction;
use crate::QueryPathOptions;
use search_text::is_js_whitespace;

/// Find the file paths an explore query names, resolved against `indexed_paths`, and the query without them.
///
/// Resolution is the detector: path-shaped non-paths (`and/or`, `gen_server:call/2`, `non-blocking`) match nothing
/// and stay. Three passes over the whitespace tokens: slashed paths and dotted basenames (`path_pass`), then
/// extension-less kebab basenames (`kebab_pass`), then prose line ranges bound to a single pinned file
/// (`line_anchor_pass`). An empty query or index, or a query nothing was taken from, comes back unchanged.
pub fn extract_query_paths(
    query: &str,
    indexed_paths: &[String],
    options: &QueryPathOptions,
) -> QueryPathExtraction {
    let passthrough = QueryPathExtraction {
        stripped_query: query.to_string(),
        ..QueryPathExtraction::default()
    };
    if query.trim_matches(is_js_whitespace).is_empty() || indexed_paths.is_empty() {
        return passthrough;
    }
    let mut state = PinState {
        tokens: query
            .split(is_js_whitespace)
            .filter(|t| !t.is_empty())
            .collect(),
        indexed_paths,
        index: LowerPathIndex::new(indexed_paths),
        max_pins: options.max_pins.unwrap_or(8).max(1),
        max_matches_per_span: options.max_matches_per_span.unwrap_or(3).max(1),
        exists_on_disk: options.exists_on_disk,
        symbol_files: options.symbol_files,
        consumed: HashSet::new(),
        pinned: Vec::new(),
        pinned_seen: HashSet::new(),
        unresolved: Vec::new(),
        anchors: Vec::new(),
        set_aside: Vec::new(),
        single_file_at: Vec::new(),
        symbol_tokens: None,
        definers_of: HashMap::new(),
    };
    path_pass(&mut state);
    kebab_pass(&mut state);
    line_anchor_pass(&mut state);
    if state.consumed.is_empty() {
        return passthrough;
    }

    let stripped: Vec<&str> = (0..state.tokens.len())
        .filter(|i| !state.consumed.contains(i))
        .map(|i| state.tokens[i])
        .collect();
    let mut anchors = Vec::new();
    for anchor in state.anchors {
        if !anchors.contains(&anchor) {
            anchors.push(anchor);
        }
    }
    // A file another span pinned outright (the query also wrote its full path) was not set aside after all.
    let set_aside = state
        .set_aside
        .into_iter()
        .map(|mut s| {
            s.files.retain(|f| !state.pinned_seen.contains(f));
            s
        })
        .filter(|s| !s.files.is_empty())
        .collect();
    QueryPathExtraction {
        stripped_query: stripped.join(" "),
        pinned_files: state.pinned,
        unresolved_path_spans: state.unresolved,
        line_anchors: anchors,
        set_aside_matches: set_aside,
    }
}
