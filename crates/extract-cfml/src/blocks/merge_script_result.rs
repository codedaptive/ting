//! The merge half of the fork's `delegateScriptTag` (cfml-extractor.ts).

use super::BlockTarget;
use ::extract_base::markup::contains_edge;
use ::shared_model::{EdgeKind, ExtractionResult, Language, Node, NodeKind};
use std::collections::HashSet;

impl BlockTarget<'_> {
    /// Merges `result`, a `<cfscript>` body's extraction, into the file, every line moved down `start_row`. The
    /// body's own file node, and every edge touching it, is dropped: the file already has its node, and each merged
    /// symbol gets a `contains` edge from `parent_id`. With `parent_class` set (the block sits at component scope, as
    /// in ColdBox's ModuleConfig) the functions declared at the body's top level are the component's methods, and
    /// every merged symbol is qualified under it (`configure` is `ModuleConfig::configure`); closures nested in a
    /// function stay functions. A reference with no owner, or owned by the body's file node, is `parent_id`'s; so is
    /// one owned by a top-level `var x = helper()`: the body is a function body, so `x` is a local and `helper` the
    /// enclosing function's callee. Top-level functions keep their own calls.
    pub fn merge_script_result(
        &mut self,
        result: ExtractionResult,
        start_row: u32,
        parent_id: &str,
        parent_class: Option<&str>,
    ) {
        let inner_file = result.nodes.iter().find(|n| n.kind == NodeKind::File).map(|n| n.id.clone()).unwrap_or_default();
        let (top_level, local_vars) = top_level_ids(&result, &inner_file);
        for node in result.nodes.into_iter().filter(|n| n.kind != NodeKind::File) {
            let node = rescope(node, start_row, self.language, parent_class, &top_level);
            self.result.edges.push(contains_edge(parent_id, &node.id));
            self.result.nodes.push(node);
        }
        for mut edge in result.edges.into_iter().filter(|e| e.source != inner_file && e.target != inner_file) {
            edge.line = edge.line.map(|l| if l == 0 { l } else { l + start_row });
            self.result.edges.push(edge);
        }
        for mut reference in result.unresolved_references {
            reference.line += start_row;
            reference.file_path = Some(self.file_path.to_string());
            reference.language = Some(self.language);
            let from = reference.from_node_id.as_str();
            if from.is_empty() || from == inner_file || local_vars.contains(from) {
                reference.from_node_id = parent_id.to_string();
            }
            self.result.unresolved_references.push(reference);
        }
    }
}

/// The ids the body's file node contains (its top-level symbols), and those of them that are variables or
/// constants: `var x = …` locals of the enclosing function, which the fragment-as-module parse mints as
/// declarations.
fn top_level_ids(result: &ExtractionResult, inner_file: &str) -> (HashSet<String>, HashSet<String>) {
    let top_level: HashSet<String> = result
        .edges
        .iter()
        .filter(|e| e.kind == EdgeKind::Contains && e.source == inner_file)
        .map(|e| e.target.clone())
        .collect();
    let local_vars = result
        .nodes
        .iter()
        .filter(|n| top_level.contains(&n.id) && matches!(n.kind, NodeKind::Variable | NodeKind::Constant))
        .map(|n| n.id.clone())
        .collect();
    (top_level, local_vars)
}

/// `node` moved down `start_row` lines in `language`, and under `parent_class` when set: a top-level function there
/// is a method.
fn rescope(
    mut node: Node,
    start_row: u32,
    language: Language,
    parent_class: Option<&str>,
    top_level: &HashSet<String>,
) -> Node {
    node.start_line += start_row;
    node.end_line += start_row;
    node.language = language;
    if let Some(class) = parent_class {
        if node.kind == NodeKind::Function && top_level.contains(&node.id) {
            node.kind = NodeKind::Method;
        }
        node.qualified_name = format!("{class}::{}", node.qualified_name);
    }
    node
}
