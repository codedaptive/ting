//! `not_found_completeness`: whether an answer for a symbol not found may be missing it.

use tool_protocol::ProjectHandle;
use reference_data::reference_name_tail;
use graph_data::GraphError;

use crate::{reason_details, unheld_paths, Completeness, ReasonKind};
use tool_support_folder::{size_exceeded_not_indexed_count, stored_not_indexed_counts};
use tool_support_lookup::{failed_references, unlinked_reference_sites};

/// The judgement of a callers or impact answer for `symbol` not found (SPEC-codegraph-server rules 45-47), its
/// reasons in rule 46's order: `unresolved` counts the failed references named `symbol` or its simple name
/// (`reference_name_tail`: `Widget::missing` also counts `missing`, as a found symbol is judged by its simple name),
/// each reference once (`unlinked_reference_sites`), named by `symbol`; `not-indexed` counts the source files not in
/// the index, which could hold the symbol, and `DataFiles` (a count, not a reason) the data files and ignored paths, both from what the index
/// holds (`stored_not_indexed_counts`, with the project's custom extensions) and its over-size source files
/// (`size_exceeded_not_indexed_count`, counted in `not-indexed`) and the paths a sparse folder with no base does not hold (`unheld_paths`).
/// `incomplete-index` is added when
/// the answer finishes (`Completeness::add_state`). A failed read is returned for the caller to report.
pub fn not_found_completeness(project: &dyn ProjectHandle, symbol: &str) -> Result<Completeness, GraphError> {
    let mut judged = Completeness::default();
    let tail = reference_name_tail(symbol, None);
    let names: &[&str] = if tail == symbol { &[symbol] } else { &[symbol, &tail] };
    judged.add(reason_details(ReasonKind::Unresolved, unlinked_reference_sites(failed_references(project.graph()), names)?.len(), &[symbol]));
    let store = project.graph();
    let overrides = project.sources().load_scan_config(project.root()).overrides;
    let mut not_indexed = stored_not_indexed_counts(store, |key| store.metadata(key), Some(&overrides))? + unheld_paths(project);
    not_indexed.code += size_exceeded_not_indexed_count(store, Some(&overrides), project.root(), project.sources())?;
    judged.add(reason_details(ReasonKind::NotIndexed, not_indexed.code, &[]));
    judged.add(reason_details(ReasonKind::DataFiles, not_indexed.data, &[]));
    Ok(judged)
}
