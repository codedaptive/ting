//! Call-site lines belonging to one CLI neighbour row.

use ::shared::Edge;
use ::graph::graph::call_sites::call_site_lines;

/// Selects the row's near-end edges so other neighbours' sites do not appear in its sorted, distinct lines.
pub(super) fn own_call_site_lines(command: &str, edges: &[Edge], id: &str) -> Vec<u32> {
    call_site_lines(
        &edges
            .iter()
            .filter(|edge| match command {
                "callers" => edge.source == id,
                _ => edge.target == id,
            })
            .cloned()
            .collect::<Vec<_>>(),
    )
}
