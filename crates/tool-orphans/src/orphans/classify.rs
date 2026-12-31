//! `classify`: the orphan rule over the added symbols, after the `exclusion` chain (fork orphans.ts `findOrphans`, "classify").

use super::counted_uses::counted_uses;
use super::exclusion::exclusion;
use super::exclusion_kind::Exclusion;
use super::external_by_type::external_by_type;
use super::run_state::RunState;
use super::suspect::Suspect;
use super::{is_guess, IncomingUse, OrphanNode};
use crate::report::{GuessEdge, GuessedEntry, OrphanEntry, OrphansReport};
use serde_json::Value;
use shared::EdgeKind;
use store::StoreError;
use tool_support::queries_shared::is_type_use_edge;

/// Classifies each added symbol, in order: excluded as a test, an entry point, an implementation, or a constructor of
/// a used type (each counted in `report.excluded`); used, when it has a certain counted use (dropped); guessed, when
/// every counted use is a guess (pushed to `report.guessed` with those edges); else a suspect, returned for the
/// unresolved-reference and text-mention checks.
pub(super) fn classify(
    st: &mut RunState<'_>,
    added: &[OrphanNode],
    report: &mut OrphansReport,
) -> Result<Vec<Suspect>, StoreError> {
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
                type_qualified: u.kind.parse::<EdgeKind>().is_ok_and(|kind| is_type_use_edge(kind, u.metadata.as_ref())),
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
