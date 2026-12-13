//! Declaration-only damping is a graph probe over candidate files, never a substitute dominant-file policy.
use graph::graph::reader::GraphReader;
use shared::{EdgeKind, NodeKind};
use std::collections::HashSet;
use tool_explore_gather::is_interface_owned_member;
use tool_support_project::IndexedProject;
pub(crate) fn ambient_declaration_files(project: &IndexedProject, paths: &[String]) -> HashSet<String> {
    let graph = project.graph();
    let mut found = HashSet::new();
    for path in paths {
        let nodes = graph.nodes_by_file(path);
        let members = nodes
            .iter()
            .filter(|n| is_interface_owned_member(project, n))
            .map(|n| n.id.clone())
            .collect::<HashSet<_>>();
        let declared = nodes
            .iter()
            .filter(|n| {
                !matches!(n.kind, NodeKind::File | NodeKind::Import | NodeKind::Export | NodeKind::Parameter)
                    && !members.contains(&n.id)
            })
            .collect::<Vec<_>>();
        if declared.is_empty()
            || declared.iter().any(|n| {
                !matches!(
                    n.kind,
                    NodeKind::Interface
                        | NodeKind::TypeAlias
                        | NodeKind::Enum
                        | NodeKind::EnumMember
                        | NodeKind::Namespace
                )
            })
        {
            continue;
        }
        let ids = nodes.iter().filter(|n| !members.contains(&n.id)).map(|n| n.id.clone()).collect::<Vec<_>>();
        if !graph.outgoing_edges_from(&ids, &[EdgeKind::Calls, EdgeKind::Instantiates]).is_empty() {
            continue;
        }
        let incoming = graph.incoming_edges_to(&ids, &[]);
        let sources = incoming.iter().map(|e| e.source.clone()).collect::<Vec<_>>();
        let sources = graph.nodes_by_ids(&sources);
        if incoming.iter().any(|e| sources.get(&e.source).is_some_and(|n| n.file_path != *path)) {
            continue;
        }
        found.insert(path.clone());
    }
    found
}
