//! `affected_completeness`: whether an affected answer may be missing edges (SPEC-ting-server rules 45, 46 and
//! 48).

use ::graph::graph::reader::GraphReader;
use ::shared::{js_number_string, Edge, EdgeKind, Node};
use ::tool_support::completeness::{nodes_completeness, Completeness};
use ::tool_support::project::IndexedProject;
use ::tool_support::queries_shared::mark_edge;
use std::collections::HashSet;

/// The reasons `nodes_completeness` gives for the nodes the answer asks about, every node of the `changed` files,
/// then the ones it passes through, the target node of each edge of `walked` (`inbound_file_edges`' triples), each
/// node once; with the distinct `walked` edges (by source, target, kind, line and column) that `mark_edge`, judged
/// from the edge's source file to its target node's file, marks name-only, and, when `cut_at` is given, `cut short by
/// depth <n>` with `<n>` that depth as JavaScript writes it. Reads through `project`'s graph, inside the answer's
/// one-state read; `incomplete-index` and `stale` are the caller's to add (`Completeness::add_state`).
pub(super) fn affected_completeness(
    project: &IndexedProject,
    changed: &[String],
    walked: &[(Edge, String, Node)],
    cut_at: Option<f64>,
) -> Completeness {
    let mut seen = HashSet::new();
    let nodes: Vec<Node> = changed
        .iter()
        .flat_map(|file| project.graph().nodes_by_file(file))
        .chain(walked.iter().map(|(_, _, target)| target.clone()))
        .filter(|node| seen.insert(node.id.clone()))
        .collect();
    let mut name_only: HashSet<(&str, &str, EdgeKind, Option<u32>, Option<u32>)> = HashSet::new();
    for (edge, source_file, target) in walked {
        if mark_edge(edge.kind, edge.metadata.as_ref(), Some(source_file), Some(&target.file_path)).name_only {
            name_only.insert((&edge.source, &edge.target, edge.kind, edge.line, edge.column));
        }
    }
    let words = cut_at.map(|depth| format!("depth {}", js_number_string(depth)));
    nodes_completeness(project, &nodes, name_only.len(), words.as_deref())
}
