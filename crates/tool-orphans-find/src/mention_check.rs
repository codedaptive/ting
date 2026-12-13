//! `mention_check`: the text-mention check (fork orphans.ts `findOrphans`, "text-mention check").

use tool_orphans_graph::file_lines;
use super::search_once::HitLines;
use tool_orphans_mentions::is_ident_char;
use super::outside_count::outside_count;
use tool_orphans_graph::RunState;
use super::search_once::search_once;
use super::classify::Suspect;
use tool_orphans_mentions::{mention_batches, mention_pattern_bytes, MENTION_SEARCH_CAP};
use tool_orphans_model::{OrphanNode, OrphansError};
use tool_orphans_report::{GuessedEntry, MentionEvidence, OrphansReport, EVIDENCE_KEPT};
use std::collections::HashMap;

/// Searches the suspects' identifier names (an operator such as `==` is not searched) in batches; a batch whose run
/// dropped hits is searched again for its names still lacking a mention while that settles some, and a name a
/// batched run cannot settle is searched alone with room for its unmentioned suspects' own spans. A suspect with a
/// hit line outside its own span is guessed with those lines as evidence (the first `EVIDENCE_KEPT`, all counted);
/// the rest are orphaned. A name the lone run still cannot settle is `MentionSearchIncomplete`.
pub(super) fn mention_check(
    st: &mut RunState<'_>,
    left: Vec<Suspect>,
    report: &mut OrphansReport,
) -> Result<(), OrphansError> {
    let mut names: Vec<String> = Vec::new();
    let mut by_name: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, x) in left.iter().enumerate() {
        if x.s.name.is_empty() || !x.s.name.chars().all(is_ident_char) {
            continue;
        }
        by_name
            .entry(x.s.name.clone())
            .or_insert_with(|| {
                names.push(x.s.name.clone());
                Vec::new()
            })
            .push(i);
    }
    let mut hits = HitLines::new();
    let unmentioned = |hits: &HitLines, name: &str| -> Vec<usize> {
        by_name.get(name).into_iter().flatten().copied().filter(|&i| outside_count(hits, &left[i].s) == 0).collect()
    };
    let mut pending = names;
    let mut stuck: Vec<String> = Vec::new();
    while !pending.is_empty() {
        let mut again = Vec::new();
        for batch in mention_batches(&pending, mention_pattern_bytes()) {
            if !search_once(st, &mut hits, report, &batch, MENTION_SEARCH_CAP)? {
                continue;
            }
            let still: Vec<String> = batch.iter().filter(|name| !unmentioned(&hits, name).is_empty()).cloned().collect();
            if still.len() < batch.len() {
                again.extend(still);
            } else {
                stuck.extend(still);
            }
        }
        pending = again;
    }
    for name in &stuck {
        let own = unmentioned(&hits, name).into_iter().map(|i| own_hit_bound(st, &left[i].s)).max().unwrap_or(0);
        if search_once(st, &mut hits, report, std::slice::from_ref(name), MENTION_SEARCH_CAP + own)?
            && !unmentioned(&hits, name).is_empty()
        {
            return Err(OrphansError::MentionSearchIncomplete(format!(
                "the text-mention search for \"{name}\" dropped hits past its cap and kept none outside the symbol's own span (a file changed during the run?); orphans will not call it orphaned without that check — run it again"
            )));
        }
    }
    for x in left {
        let mention_count = outside_count(&hits, &x.s);
        if mention_count == 0 {
            report.orphans.push(x.entry);
            continue;
        }
        report.guessed.push(GuessedEntry {
            entry: x.entry,
            edges: Vec::new(),
            unresolved: Vec::new(),
            mentions: kept_mentions(&hits, &x.s),
            edge_count: 0,
            unresolved_count: 0,
            mention_count,
        });
    }
    Ok(())
}

/// At most how many of a lone search's hits can lie inside `s`'s own span: the span's lines holding the name at all
/// (a superset of the word matches, one hit per line), or every line of the span when the file cannot be read.
fn own_hit_bound(st: &mut RunState<'_>, s: &OrphanNode) -> usize {
    let Some(lines) = file_lines(st, &s.path) else {
        return s.end_line.saturating_sub(s.start_line) as usize + 1;
    };
    let from = s.start_line.saturating_sub(1) as usize;
    let count = (s.end_line as usize).saturating_sub(from);
    lines.iter().skip(from).take(count).filter(|line| line.contains(s.name.as_str())).count()
}

/// `s`'s first `EVIDENCE_KEPT` hit lines outside its own span, by path then line.
fn kept_mentions(hits: &HitLines, s: &OrphanNode) -> Vec<MentionEvidence> {
    hits.get(&s.name)
        .into_iter()
        .flatten()
        .flat_map(|(path, lines)| lines.iter().map(move |&line| (path, line)))
        .filter(|&(path, line)| !(*path == s.path && line >= s.start_line && line <= s.end_line))
        .take(EVIDENCE_KEPT)
        .map(|(path, line)| MentionEvidence { path: path.clone(), line })
        .collect()
}
