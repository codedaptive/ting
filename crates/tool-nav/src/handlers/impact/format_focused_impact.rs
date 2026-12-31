//! Format a whole-repository impact radius partitioned by session focus.

use std::collections::HashSet;

use ::shared::Node;
use ::tool_support::handlers::focus::split_by_focus;

/// The fork's `formatImpact`: the headline counts all inside symbols, or with none inside reads
/// `No impact found in the index for "X"` (SPEC-codegraph-server rule 47); both sides are grouped by file in
/// first-seen order. Outside symbols follow under their own heading, never omitted from the full radius. An entry
/// whose id is in `uncertain` reads `name:line [reached only through uncertain edges]` (SPEC-codegraph-server
/// rule 49), inside and outside the focus alike.
pub(crate) fn format_focused_impact(
    symbol: &str,
    nodes: &[Node],
    prefixes: Option<&[String]>,
    uncertain: &HashSet<String>,
) -> String {
    let (inside, outside) = split_by_focus(nodes, prefixes);
    let heading = if inside.is_empty() {
        format!("No impact found in the index for \"{symbol}\"")
    } else {
        format!("**Impact: \"{symbol}\" affects {} symbols**", inside.len())
    };
    let mut lines = vec![heading, String::new()];
    list_by_file(&inside, uncertain, &mut lines);
    if !outside.is_empty() {
        lines.push(format!("## Outside focus ({})", outside.len()));
        lines.push(String::new());
        list_by_file(&outside, uncertain, &mut lines);
    }
    lines.join("\n")
}

fn list_by_file(nodes: &[Node], uncertain: &HashSet<String>, lines: &mut Vec<String>) {
    let mut files: Vec<(&str, Vec<&Node>)> = Vec::new();
    for node in nodes {
        match files.iter_mut().find(|(path, _)| *path == node.file_path) {
            Some((_, list)) => list.push(node),
            None => files.push((&node.file_path, vec![node])),
        }
    }
    for (path, list) in files {
        lines.push(format!("**{path}:**"));
        let names: Vec<String> = list
            .iter()
            .map(|n| {
                let mark = if uncertain.contains(&n.id) { " [reached only through uncertain edges]" } else { "" };
                let test = if ::shared::mark_test_entry(&n.file_path) { " [test]" } else { "" };
                format!("{}:{}{test}{mark}", n.name, n.start_line)
            })
            .collect();
        lines.push(names.join(", "));
        lines.push(String::new());
    }
}
