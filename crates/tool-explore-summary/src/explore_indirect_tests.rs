use crate::{explore_blast_file_list, explore_blast_more};
use graph_traversal::GraphTraverser;
use shared_files::is_test_file;
use shared_model::Node;
use std::collections::HashSet;
use tool_support_focus::in_focus;
pub(crate) fn explore_indirect_tests(
    traverser: &GraphTraverser<'_>,
    direct: &[Node],
    prefixes: Option<&[String]>,
) -> String {
    // The fork bounds fan-in at 64 lookups and searches only caller hops two and three.
    let mut budget = 64;
    let mut visited = direct.iter().map(|n| n.id.clone()).collect::<HashSet<_>>();
    let mut frontier = direct.to_vec();
    for _ in 2..=3 {
        let mut next = Vec::new();
        let mut found = Vec::new();
        for node in frontier {
            if budget == 0 {
                break;
            }
            budget -= 1;
            for hit in traverser.get_callers(&node.id, 1) {
                let n = hit.node;
                if !in_focus(&n.file_path, prefixes) || !visited.insert(n.id.clone()) {
                    continue;
                }
                let path = n.file_path.replace('\\', "/");
                if is_test_file(&path) {
                    if !found.contains(&path) {
                        found.push(path);
                    }
                } else {
                    next.push(n);
                }
            }
        }
        if !found.is_empty() {
            return format!(
                "; tested via callers: {}{}",
                explore_blast_file_list(&found.iter().collect::<Vec<_>>(), 2),
                explore_blast_more(found.len(), 2, "")
            );
        }
        frontier = next;
        if frontier.is_empty() || budget == 0 {
            break;
        }
    }
    if budget == 0 {
        "; no test calls this directly".into()
    } else {
        format!("; no tests found within 3 caller hops{}", if prefixes.is_some() { " in focus" } else { "" })
    }
}
