//! `fold_script_result`: the fork's `foldScriptResult` (`src/extraction/sfc-script.ts`).

use std::collections::HashSet;

use super::ScriptFold;
use ::extract_base::markup::contains_edge;
use ::kernel::ids::file_node_id;
use ::shared_model::EdgeKind;
use ::shared_model::ExtractionResult;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;

/// What a per-instance block does at its top level, as opposed to what it imports.
const INSTANCE_REF_KINDS: [ReferenceKind; 4] = [
    ReferenceKind::Edge(EdgeKind::Calls),
    ReferenceKind::Edge(EdgeKind::References),
    ReferenceKind::Edge(EdgeKind::Instantiates),
    ReferenceKind::FunctionRef,
];

/// Moves `result`, one script block's extraction, into `sink`, the component file's. The block's file node
/// (`file:<path>`) is dropped: the component file has one. Every other node moves `line_offset` lines down and
/// takes the component's language; one that nothing in the block contains (other than the block's file) gets a
/// `contains` edge from the component instead. The block file's `contains` edges are dropped; other edges, the
/// references and the errors move down too (an edge or error line only when set and not 0), and the references
/// take the component's path and language. In a per-instance block, what the block's file or a top-level
/// constant or variable (its initializer) does is the component's: such an edge (other than `imports` and
/// `contains`) and such a `calls`, `references`, `instantiates` or `function_ref` reference move to the
/// component. Imports, and everything a module-level block does, stay with the file.
pub fn fold_script_result(result: ExtractionResult, fold: &ScriptFold, sink: &mut ExtractionResult) {
    let block_file = file_node_id(&fold.file_path);
    let parented: HashSet<String> = result
        .edges
        .iter()
        .filter(|e| e.kind == EdgeKind::Contains && e.source != block_file)
        .map(|e| e.target.clone())
        .collect();
    let instance_values: HashSet<String> = if fold.per_instance {
        result
            .nodes
            .iter()
            .filter(|n| matches!(n.kind, NodeKind::Constant | NodeKind::Variable) && !parented.contains(&n.id))
            .map(|n| n.id.clone())
            .collect()
    } else {
        HashSet::new()
    };
    let runs_as_component = |id: &str| fold.per_instance && (id == block_file || instance_values.contains(id));

    for mut node in result.nodes {
        if node.kind == NodeKind::File {
            continue;
        }
        node.start_line += fold.line_offset;
        node.end_line += fold.line_offset;
        node.language = fold.language;
        if !parented.contains(&node.id) {
            sink.edges.push(contains_edge(&fold.component_id, &node.id));
        }
        sink.nodes.push(node);
    }
    for mut edge in result.edges {
        if edge.kind == EdgeKind::Contains && edge.source == block_file {
            continue;
        }
        edge.line = edge.line.map(|l| if l == 0 { l } else { l + fold.line_offset });
        if runs_as_component(&edge.source) && !matches!(edge.kind, EdgeKind::Imports | EdgeKind::Contains) {
            edge.source = fold.component_id.clone();
        }
        sink.edges.push(edge);
    }
    for mut reference in result.unresolved_references {
        reference.line += fold.line_offset;
        reference.file_path = Some(fold.file_path.clone());
        reference.language = Some(fold.language);
        if runs_as_component(&reference.from_node_id) && INSTANCE_REF_KINDS.contains(&reference.reference_kind) {
            reference.from_node_id = fold.component_id.clone();
        }
        sink.unresolved_references.push(reference);
    }
    for mut error in result.errors {
        error.line = error.line.map(|l| if l == 0 { l } else { l + fold.line_offset });
        sink.errors.push(error);
    }
}
