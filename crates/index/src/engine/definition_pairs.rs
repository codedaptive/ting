//! `definition_pairs`: the (file, name) pairs of the nodes stored for some files.

use std::collections::BTreeSet;

use ::store::NodeReads;
use ::store::StoreError;

pub(crate) fn definition_pairs<S: NodeReads + ?Sized>(
    store: &S,
    paths: &[String],
) -> Result<BTreeSet<(String, String)>, StoreError> {
    let mut pairs = BTreeSet::new();
    for path in paths {
        pairs.extend(store.nodes_by_file(path)?.into_iter().map(|node| (path.clone(), node.name)));
    }
    Ok(pairs)
}
