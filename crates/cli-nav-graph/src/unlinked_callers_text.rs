//! The unlinked-callers note of the `callers` text answer, the same note the MCP callers answer carries
//! (`tool_support`'s `neighbour_answer`). It reads a real store, so the validation test of the CLI graph commands
//! covers it rather than a sibling `_tests.rs`.

use tool_protocol::ProjectHandle;
use cli_nav_traversal::CollectedDefinition;
use ::shared_model::Node;

/// The note for the distinct names of `targets`, in order, when `command` is `callers` and some definition in
/// `collected` has no callers; empty otherwise, or when no failed reference carries those names. A store read error
/// is returned as the command's failure.
pub(super) fn unlinked_callers_text(
    project: &dyn ProjectHandle,
    command: &str,
    targets: &[Node],
    collected: &[CollectedDefinition],
) -> Result<String, String> {
    if command != "callers" || collected.iter().all(|definition| !definition.nodes.is_empty()) {
        return Ok(String::new());
    }
    tool_support_lookup::unlinked_names_note(tool_support_lookup::failed_references(project.graph()), targets).map_err(|error| error.to_string())
}
