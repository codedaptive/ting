//! Assemble context once retrieval has supplied its final graph; source errors remain errors.
use crate::{BuildContextOptions, CodeBlock, ContextStats, TaskContext};
use graph_traversal::Subgraph;
use search_text::js_length;
use shared_model::{Node, NodeKind};
pub fn build_task_context(
    query: &str,
    subgraph: Subgraph,
    opts: &BuildContextOptions,
    read: &mut dyn FnMut(&Node) -> Result<Option<String>, String>,
) -> Result<TaskContext, String> {
    let entries = subgraph.roots.iter().filter_map(|id| subgraph.get(id).cloned()).collect::<Vec<_>>();
    let mut priority = entries.clone();
    for kinds in [&[NodeKind::Function, NodeKind::Method][..], &[NodeKind::Class][..]] {
        priority.extend(
            subgraph
                .nodes()
                .iter()
                .filter(|n| !subgraph.roots.contains(&n.id) && kinds.contains(&n.kind))
                .cloned(),
        );
    }
    let mut blocks = Vec::new();
    if opts.include_code {
        for n in priority {
            if blocks.len() >= opts.max_code_blocks {
                break;
            }
            let Some(code) = read(&n)?.filter(|c| !c.is_empty()) else {
                continue;
            };
            let content = if js_length(&code) > opts.max_code_block_size {
                // `shared_text::utf16_prefix` cuts only at valid UTF-8 boundaries when a surrogate pair straddles the cap.
                format!("{}\n... (truncated) ...", ::shared_text::utf16_prefix(&code, opts.max_code_block_size))
            } else {
                code
            };
            blocks.push(CodeBlock {
                content,
                file_path: n.file_path.clone(),
                start_line: n.start_line,
                end_line: n.end_line,
                language: n.language,
                node: Some(n),
            });
        }
    }
    let mut related = subgraph.nodes().iter().map(|n| n.file_path.clone()).collect::<Vec<_>>();
    related.sort();
    related.dedup();
    let names = entries.iter().take(3).map(|n| n.name.as_str()).collect::<Vec<_>>().join(", ");
    let remaining = if entries.len() > 3 { format!(" and {} more", entries.len() - 3) } else { String::new() };
    let summary=format!("Found {} relevant code symbols across {} files. Key entry points: {names}{remaining}. {} relationships identified.",subgraph.len(),related.len(),subgraph.edges.len());
    let stats = ContextStats {
        node_count: subgraph.len(),
        edge_count: subgraph.edges.len(),
        file_count: related.len(),
        code_block_count: blocks.len(),
        total_code_size: blocks.iter().map(|b| js_length(&b.content)).sum(),
    };
    Ok(TaskContext {
        query: query.into(),
        subgraph,
        entry_points: entries,
        code_blocks: blocks,
        related_files: related,
        summary,
        stats,
    })
}
