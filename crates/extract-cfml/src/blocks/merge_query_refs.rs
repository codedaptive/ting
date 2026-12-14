//! The merge half of the fork's `delegateQueryTag` (cfml-extractor.ts).

use super::BlockTarget;
use ::shared_model::{ExtractionResult, NodeKind};

impl BlockTarget<'_> {
    /// Takes the references of `result`, a `<cfquery>` body's extraction, lines moved down `start_row`, with the
    /// file's path and language; one with no owner, or owned by the body's own file node, is `parent_id`'s. The
    /// body's nodes and edges are dropped.
    pub fn merge_query_refs(&mut self, result: ExtractionResult, start_row: u32, parent_id: &str) {
        let inner_file = result.nodes.iter().find(|n| n.kind == NodeKind::File).map(|n| n.id.clone());
        for mut reference in result.unresolved_references {
            reference.line += start_row;
            reference.file_path = Some(self.file_path.to_string());
            reference.language = Some(self.language);
            if reference.from_node_id.is_empty() || inner_file.as_ref() == Some(&reference.from_node_id) {
                reference.from_node_id = parent_id.to_string();
            }
            self.result.unresolved_references.push(reference);
        }
    }
}
