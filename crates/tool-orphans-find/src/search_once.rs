//! `search_once`: one text-mention search (fork orphans.ts `searchOnce`).

use tool_orphans_graph::file_lines;
use tool_orphans_mentions::names_in_line;
use tool_orphans_graph::RunState;
use tool_orphans_mentions::{mention_pattern, mention_pattern_bytes};
use tool_orphans_model::{OrphansError, TextHit};
use tool_orphans_report::OrphansReport;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Searches for `names`, keeping at most `max_hits` hits, and records each hit under the names it holds: with one
/// name every hit is that name's; with several, the file's own line (the search's copy when the file cannot be read)
/// says which. Raises `report.search_unread` to the run's unread-file count (the most, not the sum: each run searches
/// every indexed file). Returns whether the run dropped hits. A pattern over `mention_pattern_bytes()` is
/// `MentionSearchIncomplete` without a search; a search that cannot run is `Search`.
pub fn search_once(
    st: &mut RunState<'_>,
    hits: &mut HitLines,
    report: &mut OrphansReport,
    names: &[String],
    max_hits: usize,
) -> Result<bool, OrphansError> {
    let pattern = mention_pattern(names);
    let budget = mention_pattern_bytes();
    if pattern.len() > budget {
        let head: String = names.first().map(|name| name.chars().take(40).collect()).unwrap_or_default();
        return Err(OrphansError::MentionSearchIncomplete(format!(
            "a name is too long to search for ({} bytes of pattern, over {budget}): \"{head}…\" cannot be checked for text mentions, so orphans will not call it orphaned",
            pattern.len()
        )));
    }
    let found = st.io.search(&pattern, max_hits).map_err(OrphansError::Search)?;
    report.search_unread = report.search_unread.max(found.unread);
    for hit in &found.hits {
        if let [only] = names {
            record(hits, only, hit);
            continue;
        }
        let lines = file_lines(st, &hit.path);
        let own_line = hit.line.checked_sub(1).and_then(|i| lines.as_ref()?.get(i as usize));
        for name in names_in_line(own_line.map_or(hit.text.as_str(), String::as_str), names) {
            record(hits, name, hit);
        }
    }
    Ok(found.truncated)
}

fn record(hits: &mut HitLines, name: &str, hit: &TextHit) {
    hits.entry(name.to_string()).or_default().entry(hit.path.clone()).or_default().insert(hit.line);
}

/// Per searched name, the distinct lines that named it, by path; sorted, so evidence reads off in path then line
/// order.
pub type HitLines = HashMap<String, BTreeMap<String, BTreeSet<u32>>>;
