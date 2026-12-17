//! `look_up_impact`: the definitions of a `impact` symbol and their impact radii, for either answer form.

use tool_protocol::ProjectHandle;
use serde_json::{Map, Value};

use graph_lookup::group_definitions;
use graph_traversal::{GraphTraverser, Subgraph};
use graph_data::GraphError;
use tool_support_completeness::not_found_completeness;
use tool_support_state::used_records;
use tool_support_arguments::clamped_number;
use tool_support_lookup::find_all_symbols;

use super::impact_completeness;
use super::impact_lookup::ImpactLookup;

/// Reads `symbol`'s impact as one try of a one-state read. `depth` defaults to 2, held to 1..=10 (a fraction walks as
/// the next whole depth, as the fork's `depth >= maxDepth` test does); `file` narrows to the definitions in that file
/// (`group_definitions`). A symbol not found is `NotFound` with `not_found_completeness`. Otherwise each definition
/// node gets its own `get_impact_radius`, in group order, judged by `impact_completeness` (SPEC-codegraph-server rules
/// 45-47) with the records of every radius node's file (`used_records`). A store error, returned or left in the
/// graph's error slot, is `Err`.
pub(crate) fn look_up_impact<'a>(
    project: &dyn ProjectHandle,
    args: &'a Map<String, Value>,
    symbol: &str,
) -> Result<ImpactLookup<'a>, GraphError> {
    let depth = clamped_number(args, "depth", 2.0, 1.0, 10.0).ceil() as u32;
    let file = args.get("file").and_then(Value::as_str);
    let matches = find_all_symbols(project, symbol);
    if let Some(err) = project.take_error() {
        return Err(err);
    }
    if matches.nodes.is_empty() {
        let completeness = not_found_completeness(project, symbol)?;
        return Ok(ImpactLookup::NotFound { depth, file, note: matches.note, completeness });
    }
    let grouped = group_definitions(&matches.nodes, file);
    let traverser = GraphTraverser::new(project.reader());
    let radii: Vec<Subgraph> =
        grouped.groups.iter().flatten().map(|node| traverser.get_impact_radius(&node.id, depth)).collect();
    let completeness = impact_completeness(project, &traverser, &radii, depth);
    let used = used_records(project, radii.iter().flat_map(Subgraph::nodes).map(|node| node.file_path.as_str()));
    if let Some(err) = project.take_error() {
        return Err(err);
    }
    Ok(ImpactLookup::Found { depth, file, note: matches.note, grouped, radii, completeness, used })
}
