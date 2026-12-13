//! `unlinked_names_note`: the unlinked-callers note for the names of a set of definitions.

use shared::Node;
use store::StoreError;

use crate::unlinked_callers_note::unlinked_callers_note;
use crate::unlinked_reference_sites::unlinked_reference_sites;
use tool_support_project::IndexedProject;

/// The unlinked-callers note (`unlinked_callers_note`) for the distinct names of `nodes`, in first-seen order,
/// over the failed references that carry them (`unlinked_reference_sites`). The bare note, with no leading blank
/// line; empty when no failed reference carries those names. A store read error is returned for the caller to
/// report: the MCP callers answer records it on the graph, and a CLI command returns it as its failure.
pub fn unlinked_names_note(project: &IndexedProject, nodes: &[Node]) -> Result<String, StoreError> {
    let mut names: Vec<&str> = Vec::new();
    for node in nodes {
        if !names.contains(&node.name.as_str()) {
            names.push(&node.name);
        }
    }
    let sites = unlinked_reference_sites(project, &names)?;
    Ok(unlinked_callers_note(&names.join(", "), &sites))
}
