use std::collections::HashSet;

use super::incoming_edges::incoming_edges;
use super::reattach_edges::reattach_edges;
use ::shared::UnresolvedReference;
use ::store::{EdgeKey, EdgeReads};
use ::store::NodeReads;
use ::store::StoreError;

pub(super) fn remove_tracked<S: NodeReads + EdgeReads + ?Sized>(
    store: &S,
    path: &str,
    rewritten: &HashSet<String>,
) -> Result<(Vec<UnresolvedReference>, Vec<EdgeKey>), StoreError> {
    let (prior, incoming) = incoming_edges(store, path, rewritten)?;
    let obsolete = incoming.iter().map(|found| EdgeKey::from(&found.edge)).collect();
    let (_, references) = reattach_edges(incoming, &prior, &[]);
    Ok((references, obsolete))
}
