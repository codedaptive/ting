//! `nodes_completeness`: whether an answer over a set of nodes may be missing edges.

use ::shared::{EdgeKind, Node, NodeKind};
use ::store::StoreError;
use graph::graph::reader::GraphReader;
use server_core::projects::ProjectHandle;
use source_files::load_scan_config;

use crate::{dispatch_reachable, reason_details, unheld_paths, Completeness, ReasonKind};
use tool_support_folder::{size_exceeded_not_indexed_count, stored_not_indexed_counts};
use tool_support_lookup::unlinked_reference_sites;
use tool_support_project::IndexedProject;

/// The reasons an answer over `nodes` may be missing edges (SPEC-ting-server rule 46): failed references
/// carrying the nodes' distinct names, first seen first (`unresolved`), the `name_only` edges the caller counted
/// (`name-only`), the nodes rule 46's dispatch set holds (`dispatch_reachable`), by distinct name (`dynamic`), the
/// source files not in the index (`not-indexed`) and the data files and ignored paths (`DataFiles`, a count, not a reason), from what the
/// index holds (`stored_not_indexed_counts`, with the project's custom extensions) and its over-size source files
/// (`size_exceeded_not_indexed_count`, counted in `not-indexed`) and the paths a sparse folder with no base does not hold
/// (`unheld_paths`), and, when `cut_short` is given, the
/// words after "cut short by" (`the limit of 20`, `depth 2`; `cut-short`).
/// `callers_completeness` and `impact_completeness` call it. A failed store read goes to the graph's error slot
/// (`record_error`), which the answer reports as its failure; the read counts as 0 here,
/// and a failed read of a node's owners counts as no owner.
///
/// Not judged here: `incomplete-index` and `stale`, which the state the answer was read from and the files it used
/// give, are added when the answer finishes (`Completeness::add_state`, in `one_state_text` and `one_state_json`).
pub fn nodes_completeness<'a>(
    project: &IndexedProject,
    nodes: impl IntoIterator<Item = &'a Node>,
    name_only: usize,
    cut_short: Option<&str>,
) -> Completeness {
    let mut names: Vec<&str> = Vec::new();
    let mut dynamic: Vec<&str> = Vec::new();
    for node in nodes {
        if !names.contains(&node.name.as_str()) {
            names.push(&node.name);
        }
        if !dynamic.contains(&node.name.as_str())
            && dispatch_reachable(node.kind, node.language, node.visibility, node.is_static, || {
                owner_kinds(project, &node.id)
            })
        {
            dynamic.push(&node.name);
        }
    }
    let unresolved = counted(project, unlinked_reference_sites(project, &names).map(|sites| sites.len()));
    let store = project.graph().store();
    let overrides = load_scan_config(project.root()).overrides;
    let mut not_indexed =
        counted(project, stored_not_indexed_counts(store, store, Some(&overrides))) + unheld_paths(project);
    not_indexed.code += counted(project, size_exceeded_not_indexed_count(store, Some(&overrides), project.root()));
    let mut judged = Completeness::default();
    judged.add(reason_details(ReasonKind::Unresolved, unresolved, &names));
    judged.add(reason_details(ReasonKind::NameOnly, name_only, &[]));
    judged.add(reason_details(ReasonKind::Dynamic, 0, &dynamic));
    judged.add(reason_details(ReasonKind::NotIndexed, not_indexed.code, &[]));
    judged.add(reason_details(ReasonKind::DataFiles, not_indexed.data, &[]));
    if let Some(words) = cut_short {
        judged.add(reason_details(ReasonKind::CutShort, 0, &[words]));
    }
    judged
}

/// The count read, or none with the error kept in the graph's error slot.
fn counted<T: Default>(project: &IndexedProject, read: Result<T, StoreError>) -> T {
    read.unwrap_or_else(|error| {
        project.graph().record_error(error);
        T::default()
    })
}

/// The kinds of the nodes holding `id` by a `contains` edge, read through the graph, which keeps a failed read in its
/// error slot and answers it as none.
/// Not shared with tool-orphans' `owner_kinds`: this one reads one node's owners through the graph, only when
/// `dispatch_reachable` asks, keeping a failed read in the graph's error slot; that one batches every listed entry in
/// two reads through tool-orphans' own `OrphansStore` and returns the error.
fn owner_kinds(project: &IndexedProject, id: &str) -> Vec<NodeKind> {
    let graph = project.graph();
    let owners: Vec<String> =
        graph.incoming_edges(id, &[EdgeKind::Contains]).into_iter().map(|e| e.source).collect();
    graph.nodes_by_ids(&owners).into_values().map(|n| n.kind).collect()
}
