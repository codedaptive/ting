use super::{
    explore_blast_file_list, explore_blast_more, explore_blast_where, explore_indirect_tests,
    gather::ExploreGather,
};
use ::shared::is_test_file;
use ::shared::NodeKind;
use ::graph::graph::traversal::GraphTraverser;
use ::tool_support::handlers::focus::in_focus;
use ::tool_support::project::IndexedProject;
use std::collections::HashSet;

pub(crate) fn build_explore_blast(
    project: &IndexedProject,
    gather: &ExploreGather,
    prefixes: Option<&[String]>,
    held: &dyn Fn(&str) -> bool,
) -> Result<String, String> {
    let graph = project.graph();
    let traverser = GraphTraverser::new(graph);
    let mut seen = HashSet::new();
    let roots = gather
        .subgraph
        .nodes()
        .iter()
        .filter(|n| gather.exact_ids.contains(&n.id))
        .chain(
            gather
                .subgraph
                .roots
                .iter()
                .filter_map(|id| gather.subgraph.get(id)),
        )
        .filter(|n| seen.insert(n.id.clone()))
        .filter(|n| {
            matches!(
                n.kind,
                NodeKind::Function
                    | NodeKind::Method
                    | NodeKind::Class
                    | NodeKind::Interface
                    | NodeKind::Struct
                    | NodeKind::Union
                    | NodeKind::Trait
                    | NodeKind::Protocol
                    | NodeKind::Enum
                    | NodeKind::TypeAlias
                    | NodeKind::Component
                    | NodeKind::Constant
                    | NodeKind::Variable
                    | NodeKind::Property
                    | NodeKind::Field
            )
        })
        .filter(|n| held(&n.file_path))
        .take(5);
    let mut entries = Vec::new();
    for root in roots {
        let mut seen = HashSet::new();
        let callers = traverser
            .get_callers(&root.id, 1)
            .into_iter()
            .map(|c| c.node)
            .filter(|n| in_focus(&n.file_path, prefixes) && seen.insert(n.id.clone()))
            .filter(|n| held(&n.file_path))
            .collect::<Vec<_>>();
        if callers.is_empty() {
            continue;
        }
        let mut files = Vec::new();
        for n in &callers {
            let path = n.file_path.replace('\\', "/");
            if !files.contains(&path) {
                files.push(path);
            }
        }
        let tests: Vec<&String> = files.iter().filter(|p| is_test_file(p)).collect();
        let location = explore_blast_where(&files);
        let coverage = if tests.is_empty() {
            explore_indirect_tests(&traverser, &callers, prefixes)
        } else {
            format!(
                "; tests: {}{}",
                explore_blast_file_list(&tests, 4),
                explore_blast_more(tests.len(), 4, "")
            )
        };
        entries.push(format!(
            "- `{}` ({}:{}) — {} caller{}{}{}",
            root.name,
            root.file_path.replace('\\', "/"),
            root.start_line,
            callers.len(),
            if callers.len() == 1 { "" } else { "s" },
            location,
            coverage
        ));
    }
    if let Some(error) = graph.take_error() {
        return Err(error.to_string());
    }
    if entries.is_empty() {
        return Ok(String::new());
    }
    Ok(format!(
        "**Blast radius — what depends on these (update/verify before editing)**\n\n{}\n",
        entries.join("\n")
    ))
}
