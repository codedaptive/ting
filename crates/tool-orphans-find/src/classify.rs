//! `classify`: the orphan rule over the added symbols, after the `exclusion` chain (fork orphans.ts `findOrphans`, "classify").

use tool_orphans_graph::counted_uses;
use tool_orphans_rules::exclusion;
use tool_orphans_rules::Exclusion;
use tool_orphans_graph::external_by_type;
use tool_orphans_graph::RunState;
use tool_orphans_rules::is_guess;
use tool_orphans_model::{IncomingUse, OrphanNode};
use tool_orphans_report::{GuessEdge, GuessedEntry, OrphanEntry, OrphansReport};
use serde_json::Value;
use graph_data::GraphError;

/// Classifies each added symbol, in order: excluded as a test, an entry point, an implementation, or a constructor of
/// a used type (each counted in `report.excluded`); used, when it has a certain counted use (dropped); guessed, when
/// every counted use is a guess (pushed to `report.guessed` with those edges); else a suspect, returned for the
/// unresolved-reference and text-mention checks.
pub(super) fn classify(
    st: &mut RunState<'_>,
    added: &[OrphanNode],
    report: &mut OrphansReport,
) -> Result<Vec<Suspect>, GraphError> {
    let external_by_type = external_by_type(st, added)?;
    let mut suspects = Vec::new();
    for s in added {
        let external_conformances = match exclusion(st, s, &external_by_type)? {
            Exclusion::Test => {
                report.excluded.test += 1;
                continue;
            }
            Exclusion::Entry => {
                report.excluded.entry += 1;
                continue;
            }
            Exclusion::Implementation => {
                report.excluded.implementation += 1;
                continue;
            }
            Exclusion::Constructor => {
                report.excluded.constructor += 1;
                continue;
            }
            Exclusion::Kept(external) => external,
        };
        let uses = counted_uses(st, s);
        let entry = OrphanEntry {
            id: s.id.clone(),
            name: s.name.clone(),
            kind: s.kind.clone(),
            path: s.path.clone(),
            span: format!("L{}-L{}", s.start_line, s.end_line),
            external_conformances,
        };
        if uses.is_empty() {
            suspects.push(Suspect { s: s.clone(), entry });
        } else if uses.iter().all(|u| is_guess(&u.kind, u.metadata.as_ref(), &u.source_path, &u.target_path)) {
            let edges = guess_edges(&uses);
            report.guessed.push(GuessedEntry {
                entry,
                edge_count: edges.len(),
                edges,
                unresolved: Vec::new(),
                mentions: Vec::new(),
                unresolved_count: 0,
                mention_count: 0,
            });
        }
    }
    Ok(suspects)
}

/// The guessed uses as reported, by source path, then line, then source id. Each use was judged by `is_guess`
/// against its own target's file: a type's uses come from its whole Swift group.
fn guess_edges(uses: &[IncomingUse]) -> Vec<GuessEdge> {
    let mut edges: Vec<GuessEdge> = uses
        .iter()
        .map(|u| {
            let field = |key: &str| u.metadata.as_ref().and_then(|m| m.get(key));
            GuessEdge {
                source: u.source.clone(),
                source_name: u.source_name.clone(),
                source_path: u.source_path.clone(),
                line: u.line,
                kind: u.kind.clone(),
                resolved_by: field("resolvedBy").and_then(Value::as_str).map(str::to_string),
                confidence: field("confidence").and_then(Value::as_f64),
            }
        })
        .collect();
    edges.sort_by(|a, b| {
        a.source_path.cmp(&b.source_path).then(a.line.cmp(&b.line)).then_with(|| a.source.cmp(&b.source))
    });
    edges
}

/// A candidate with no counted use, and the entry it is listed under.
pub(super) struct Suspect {
    /// The candidate.
    pub(super) s: OrphanNode,
    /// Its entry, orphaned or guessed.
    pub(super) entry: OrphanEntry,
}
