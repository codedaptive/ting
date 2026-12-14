//! `unresolved_check`: the unresolved-reference check (fork orphans.ts `findOrphans`, "unresolved-reference check").

use tool_orphans_graph::inside_of;
use tool_orphans_graph::load_ancestors;
use tool_orphans_graph::RunState;
use tool_orphans_graph::Span;
use super::classify::Suspect;
use tool_orphans_model::{language_key, FailedRef};
use tool_orphans_mentions::ref_rank;
use tool_orphans_report::{GuessedEntry, OrphansReport, UnresolvedEvidence, EVIDENCE_KEPT};
use std::collections::{HashMap, HashSet};
use graph_data::GraphError;

/// Guesses each suspect named by a failed unresolved reference of its language family made from outside it (the
/// own-span test), with those references as evidence: most telling first (`ref_rank`), then by path, line and name;
/// the first `EVIDENCE_KEPT` kept and all counted. Adds to `report.unresolved_refs` the references that are evidence
/// for at least one suspect, each once. Returns the suspects left.
pub(super) fn unresolved_check(
    st: &mut RunState<'_>,
    suspects: Vec<Suspect>,
    report: &mut OrphansReport,
) -> Result<Vec<Suspect>, GraphError> {
    if suspects.is_empty() {
        return Ok(suspects);
    }
    let mut names: Vec<String> = Vec::new();
    for x in &suspects {
        if !names.contains(&x.s.name) {
            names.push(x.s.name.clone());
        }
    }
    let failed = st.store.failed_refs_named(&names)?;
    let from_nodes: Vec<String> = failed.iter().map(|r| r.from_node.clone()).collect();
    load_ancestors(st, &from_nodes)?;
    let mut by_name: HashMap<&str, Vec<(usize, &FailedRef)>> = HashMap::new();
    for (index, r) in failed.iter().enumerate() {
        by_name.entry(r.name_tail.as_str()).or_default().push((index, r));
    }
    let mut evidence: HashSet<usize> = HashSet::new();
    let mut left = Vec::new();
    for x in suspects {
        let language = language_key(&x.s.language);
        let containers: Vec<String> =
            st.containing.get(&x.s.id).into_iter().flatten().map(|t| t.name.clone()).collect();
        let mut refs: Vec<(u8, UnresolvedEvidence)> = by_name
            .get(x.s.name.as_str())
            .into_iter()
            .flatten()
            .filter(|(_, r)| language_key(&r.language) == language)
            .filter(|(_, r)| {
                let span =
                    Span { start_line: r.from_start, start_column: r.from_start_column, end_line: r.from_end, end_column: r.from_end_column };
                !inside_of(st, &x.s, &r.from_node, &r.from_path, &span)
            })
            .map(|&(index, r)| {
                evidence.insert(index);
                let rank = ref_rank(&r.reference_name, &r.path, &x.s.path, &containers);
                (rank, UnresolvedEvidence { name: r.reference_name.clone(), kind: r.reference_kind.clone(), path: r.path.clone(), line: r.line })
            })
            .collect();
        if refs.is_empty() {
            left.push(x);
            continue;
        }
        refs.sort_by(|(ra, a), (rb, b)| {
            ra.cmp(rb).then_with(|| a.path.cmp(&b.path)).then(a.line.cmp(&b.line)).then_with(|| a.name.cmp(&b.name))
        });
        let unresolved_count = refs.len();
        report.guessed.push(GuessedEntry {
            entry: x.entry,
            edges: Vec::new(),
            unresolved: refs.into_iter().take(EVIDENCE_KEPT).map(|(_, evidence)| evidence).collect(),
            mentions: Vec::new(),
            edge_count: 0,
            unresolved_count,
            mention_count: 0,
        });
    }
    report.unresolved_refs += evidence.len();
    Ok(left)
}
