//! `unlinked_names_note`: the unlinked-callers note for the names of a set of definitions.

use shared_model::{Node, UnresolvedReference};
use graph_data::GraphError;

use crate::unlinked_callers_note::unlinked_callers_note;
use crate::unlinked_reference_sites::unlinked_reference_sites;

/// The unlinked-callers note (`unlinked_callers_note`) for the distinct names of `nodes`, in first-seen order,
/// over the failed references that carry them (`unlinked_reference_sites`). The bare note, with no leading blank
/// line; empty when no failed reference carries those names. A store read error is returned for the caller to
/// report: the MCP callers answer records it on the graph, and a CLI command returns it as its failure.
pub fn unlinked_names_note(
    read: impl FnOnce(&[&str]) -> Result<Vec<(UnresolvedReference, Node)>, GraphError>,
    nodes: &[Node],
) -> Result<String, GraphError> {
    let mut names: Vec<&str> = Vec::new();
    for node in nodes {
        if !names.contains(&node.name.as_str()) {
            names.push(&node.name);
        }
    }
    let sites = unlinked_reference_sites(read, &names)?;
    Ok(unlinked_callers_note(&names.join(", "), &sites))
}
