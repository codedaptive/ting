use std::collections::{BTreeMap, BTreeSet};

use ::shared::Node;
use ::store::{NodeReads, StoreError};

pub(super) fn nodes_by_path<R: NodeReads + ?Sized>(
    reader: &R,
    paths: &BTreeSet<String>,
) -> Result<BTreeMap<String, Vec<Node>>, StoreError> {
    paths.iter().map(|path| Ok((path.clone(), reader.nodes_by_file(path)?))).collect()
}
