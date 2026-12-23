use ::graph::graph::reader::GraphReader;
use ::server_core::projects::ProjectHandle;
use ::source_files::load_scan_config;
use ::shared::{EdgeKind, Node, NodeKind};
use ::store::StoreError;

use super::{
    dispatch_reachable, reason_details, size_exceeded_not_indexed_count, stored_not_indexed_counts, unheld_paths,
    unresolved_names, Completeness, ReasonKind,
};
use crate::handlers::symbols::unlinked_reference_rows;
use crate::project::IndexedProject;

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
    let rows = counted(project, unlinked_reference_rows(project, &names));
    let named = unresolved_names(
        &names,
        rows.iter().map(|(r, _)| (r.reference_name.as_str(), r.reference_kind.as_str())),
    );
    let store = project.graph().store();
    let overrides = load_scan_config(project.root()).overrides;
    let mut not_indexed =
        counted(project, stored_not_indexed_counts(store, store, Some(&overrides))) + unheld_paths(project);
    not_indexed.code += counted(project, size_exceeded_not_indexed_count(store, Some(&overrides), project.root()));
    let mut judged = Completeness::default();
    judged.add(reason_details(ReasonKind::Unresolved, rows.len(), &named));
    judged.add(reason_details(ReasonKind::NameOnly, name_only, &[]));
    judged.add(reason_details(ReasonKind::Dynamic, 0, &dynamic));
    judged.add(reason_details(ReasonKind::NotIndexed, not_indexed.code, &[]));
    judged.data_files = not_indexed.data;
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
    let owners: Vec<String> = graph.incoming_edges(id, &[EdgeKind::Contains]).into_iter().map(|e| e.source).collect();
    graph.nodes_by_ids(&owners).into_values().map(|n| n.kind).collect()
}
