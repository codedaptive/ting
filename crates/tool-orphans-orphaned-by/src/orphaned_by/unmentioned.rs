//! `unmentioned`: the candidates no text outside the set and their own lines mentions (server spec rule 61, its
//! guess condition), through `orphans`' text-mention search. Tested through find_orphaned_by_tests.rs.

use tool_orphans_find::HitLines;
use tool_orphans_mentions::is_ident_char;
use tool_orphans_graph::RunState;
use tool_orphans_find::search_once;
use tool_orphans_mentions::{mention_batches, mention_pattern_bytes, MENTION_SEARCH_CAP};
use tool_orphans_model::{OrphanNode, OrphansError};
use tool_orphans_report::OrphansReport;

/// `run_orphans`' not-run words for a name the text-mention check could not settle.
const UNSETTLED: &str = "the text-mention check could not settle a name";

/// `left`, in order, less each candidate whose name a text line mentions outside every set member's lines and its
/// own (by line, as the search reports lines). The identifier names are searched in batches (`mention_batches`); a
/// name an operator such as `==` is not searched, so it has no mention. A batch whose search dropped hits past its
/// cap is searched again one name at a time for each name still without a counting mention, with room for every
/// line the set and that name's candidates hold. `Err` says why the search could not run, as `run_orphans` words
/// it: it failed, or a name stayed unsettled.
pub(super) fn unmentioned(
    st: &mut RunState<'_>,
    set: &[OrphanNode],
    left: Vec<OrphanNode>,
) -> Result<Vec<OrphanNode>, String> {
    let mut names: Vec<String> = Vec::new();
    for c in left.iter().filter(|c| !c.name.is_empty() && c.name.chars().all(is_ident_char)) {
        if !names.contains(&c.name) {
            names.push(c.name.clone());
        }
    }
    let mut hits = HitLines::new();
    // `search_once` raises the report's unread-file count; this answer does not read it.
    let mut report = OrphansReport::default();
    let unsettled = |hits: &HitLines, name: &str| left.iter().any(|c| c.name == name && !mentioned(hits, set, c));
    let set_lines: usize = set.iter().map(lines_held).sum();
    for batch in mention_batches(&names, mention_pattern_bytes()) {
        if !search_once(st, &mut hits, &mut report, &batch, MENTION_SEARCH_CAP).map_err(why)? {
            continue;
        }
        let still: Vec<&String> = batch.iter().filter(|name| unsettled(&hits, name)).collect();
        for name in still {
            let own = left.iter().filter(|c| c.name == *name).map(lines_held).max().unwrap_or(0);
            let cap = MENTION_SEARCH_CAP + set_lines + own;
            if search_once(st, &mut hits, &mut report, std::slice::from_ref(name), cap).map_err(why)?
                && unsettled(&hits, name)
            {
                return Err(UNSETTLED.into());
            }
        }
    }
    Ok(left.into_iter().filter(|c| !mentioned(&hits, set, c)).collect())
}

/// Whether a hit line of `c`'s name lies outside `c`'s own lines and outside every set member's lines.
fn mentioned(hits: &HitLines, set: &[OrphanNode], c: &OrphanNode) -> bool {
    hits.get(&c.name).into_iter().flatten().any(|(path, lines)| {
        lines.iter().any(|&line| !holds(c, path, line) && !set.iter().any(|m| holds(m, path, line)))
    })
}

fn holds(n: &OrphanNode, path: &str, line: u32) -> bool {
    n.path == path && (n.start_line..=n.end_line).contains(&line)
}

/// How many lines `n` spans: at most that many of a search's hits (one per line) lie inside it.
fn lines_held(n: &OrphanNode) -> usize {
    n.end_line.saturating_sub(n.start_line) as usize + 1
}

/// The not-run words of `run_orphans` for a search error: `search cannot run: <message>` for a search that failed,
/// else the words for a name the check could not settle.
fn why(error: OrphansError) -> String {
    match error {
        OrphansError::Search(message) => format!("search cannot run: {message}"),
        _ => UNSETTLED.into(),
    }
}
