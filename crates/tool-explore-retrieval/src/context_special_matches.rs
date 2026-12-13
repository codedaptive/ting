//! Named copybooks and exact Han filenames lead ordinary lexical candidates.
use crate::ContextSpecialEntries;
use graph::graph::cobol_copybooks::find_named_copybooks;
use graph::graph::reader::GraphReader;
use search::search::rank::SearchResult;
use shared::{EdgeKind, NodeKind};
use std::collections::HashSet;
use tool_support_project::IndexedProject;
pub(super) fn context_special_matches(
    project: &IndexedProject,
    query: &str,
    node_kinds: Option<&[NodeKind]>,
) -> Result<ContextSpecialEntries, String> {
    let graph = project.graph();
    let mut out = ContextSpecialEntries::default();
    let allows = |kind| node_kinds.map_or(true, |kinds| kinds.is_empty() || kinds.contains(&kind));
    let q = query.trim();
    let han = regex::Regex::new(r"\p{Han}").map_err(|e| e.to_string())?;
    if allows(NodeKind::File) && han.is_match(q) {
        for f in graph.all_files() {
            let name = f.path.rsplit('/').next().unwrap_or(&f.path);
            let stem = name.rsplit_once('.').map_or(name, |(s, _)| s);
            if name == q || stem == q {
                out.files.extend(
                    graph
                        .nodes_by_file(&f.path)
                        .into_iter()
                        .filter(|n| n.kind == NodeKind::File)
                        .map(|node| SearchResult { node, score: 1.0 }),
                );
            }
        }
    }
    // The whole copybook channel is gated, including declarations and the text-search exclusion set.
    if !allows(NodeKind::Import) {
        return Ok(out);
    }
    let named = find_named_copybooks(graph, query);
    let mut seen = HashSet::new();
    for cb in &named {
        out.members.insert(cb.member.to_uppercase());
        for file in &cb.files {
            let ids = graph
                .outgoing_edges(&file.id, &[EdgeKind::Contains])
                .into_iter()
                .map(|e| e.target)
                .collect::<Vec<_>>();
            let found = graph.nodes_by_ids(&ids);
            let mut defs = found
                .into_values()
                .filter(|n| !matches!(n.kind, NodeKind::Import | NodeKind::Export))
                .collect::<Vec<_>>();
            defs.sort_by(|a, b| a.start_line.cmp(&b.start_line).then(a.id.cmp(&b.id)));
            for node in defs.into_iter().take(3) {
                if seen.insert(node.id.clone()) {
                    out.copybooks.push(SearchResult { node, score: 1.0 });
                }
            }
        }
    }
    let longest = named.iter().map(|c| c.includes.len()).max().unwrap_or(0);
    for i in 0..longest {
        for cb in &named {
            if let Some(n) = cb.includes.get(i) {
                if seen.insert(n.id.clone()) {
                    out.copybooks.push(SearchResult { node: n.clone(), score: 1.0 });
                }
            }
        }
    }
    Ok(out)
}
