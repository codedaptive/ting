//! `file_import_pairs`: the distinct cross-file import pairs, the fork's `getFileImportPairs` (src/db/queries.ts at
//! 4fdda779).

use std::collections::{HashMap, HashSet};

use graph_reader::GraphReader;
use ::shared_model::{EdgeKind, NodeKind};

/// The distinct (source file, target file) pairs of `imports` edges whose source and target are both stored nodes in
/// different files: the set the fork's `SELECT DISTINCT` over edges joined to both end nodes gives. No order is
/// promised.
pub(crate) fn file_import_pairs(reader: &dyn GraphReader) -> Vec<(String, String)> {
    let file_of: HashMap<String, String> = NodeKind::ALL
        .iter()
        .flat_map(|kind| reader.nodes_by_kind(*kind))
        .map(|node| (node.id, node.file_path))
        .collect();
    let mut seen = HashSet::new();
    reader
        .outgoing_edges_from(
            &file_of.keys().cloned().collect::<Vec<String>>(),
            &[EdgeKind::Imports],
        )
        .into_iter()
        .filter_map(|edge| Some((file_of.get(&edge.source)?, file_of.get(&edge.target)?)))
        .filter(|(source, target)| source != target)
        .map(|(source, target)| (source.clone(), target.clone()))
        .filter(|pair| seen.insert(pair.clone()))
        .collect()
}
