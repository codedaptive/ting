//! `definition_pairs`: the (file, name) pairs of the nodes stored for some files.

use std::collections::BTreeSet;

use graph_api::NodeReads;
use graph_data::GraphError;

/// The distinct (file path, node name) pairs of every node `store` holds for `paths`: the fork's
/// `getNodeNamePairsByFiles` (fork `4fdda779`, `src/db/queries.ts`:5837). A sync samples them for the files it
/// touches before and after it writes, and compares the samples per file (`definition_delta`).
pub fn definition_pairs<S: NodeReads + ?Sized>(
    store: &S,
    paths: &[String],
) -> Result<BTreeSet<(String, String)>, GraphError> {
    let mut pairs = BTreeSet::new();
    for path in paths {
        pairs.extend(store.nodes_by_file(path)?.into_iter().map(|node| (path.clone(), node.name)));
    }
    Ok(pairs)
}
