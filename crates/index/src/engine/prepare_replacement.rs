use std::collections::{BTreeSet, HashSet};

use super::incoming_edges::incoming_edges;
use super::mark_below_rows::mark_below_rows;
use super::reattach_edges::reattach_edges;
use super::replacement_report::ReplacementReport;
use ::store::layer_file::LayerHides;
use ::store::{EdgeKey, EdgeReads};
use ::store::NodeReads;
use ::store::StoreError;
use crate::FileBundle;

pub(super) fn prepare_replacement<S: NodeReads + EdgeReads + ?Sized>(
    store: &S,
    bundle: &mut FileBundle,
    rewritten: &HashSet<String>,
    layer: Option<(&BTreeSet<String>, &LayerHides)>,
) -> Result<(ReplacementReport, Vec<EdgeKey>), StoreError> {
    let (prior, mut incoming) = incoming_edges(store, &bundle.path, rewritten)?;
    if incoming.is_empty() {
        return Ok((ReplacementReport::default(), Vec::new()));
    }
    if let Some((held, hides)) = layer {
        mark_below_rows(held, hides, &mut incoming);
    }
    let retained: HashSet<_> = bundle.nodes.iter().map(|node| node.id.as_str()).collect();
    let obsolete = incoming
        .iter()
        .filter(|found| !found.below && !retained.contains(found.edge.target.as_str()))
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
