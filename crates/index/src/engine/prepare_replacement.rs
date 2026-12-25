use std::collections::HashSet;

use super::incoming_edges::incoming_edges;
use super::reattach_edges::reattach_edges;
use super::replacement_report::ReplacementReport;
use ::store::{EdgeKey, EdgeReads};
use ::store::NodeReads;
use ::store::StoreError;
use crate::FileBundle;

pub(super) fn prepare_replacement<S: NodeReads + EdgeReads + ?Sized>(
    store: &S,
    bundle: &mut FileBundle,
    rewritten: &HashSet<String>,
) -> Result<(ReplacementReport, Vec<EdgeKey>), StoreError> {
    let (prior, incoming) = incoming_edges(store, &bundle.path, rewritten)?;
    if incoming.is_empty() {
        return Ok((ReplacementReport::default(), Vec::new()));
    }
    let retained: HashSet<_> = bundle.nodes.iter().map(|node| node.id.as_str()).collect();
    let obsolete = incoming
        .iter()
        .filter(|found| !retained.contains(found.edge.target.as_str()))
        .map(|found| EdgeKey::from(&found.edge))
        .collect();
    let (edges, references) = reattach_edges(incoming, &prior, &bundle.nodes);
    let report = ReplacementReport {
        edges_reattached: edges.len(),
        references_resurrected: references.len(),
    };
    bundle.edges.extend(edges);
    bundle.references.extend(references);
    Ok((report, obsolete))
}
