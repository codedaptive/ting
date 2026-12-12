use ::server_core::projects::ProjectHandle;
use ::source_files::load_scan_config;
use ::store::reference_tail::reference_name_tail;
use ::store::StoreError;

use super::{
    reason_details, size_exceeded_not_indexed_count, stored_not_indexed_counts, unheld_paths, Completeness, ReasonKind,
};
use crate::handlers::symbols::unlinked_reference_sites;
use crate::project::IndexedProject;

pub fn not_found_completeness(project: &IndexedProject, symbol: &str) -> Result<Completeness, StoreError> {
    let mut judged = Completeness::default();
    let tail = reference_name_tail(symbol, None);
    let names: &[&str] = if tail == symbol { &[symbol] } else { &[symbol, &tail] };
    judged.add(reason_details(ReasonKind::Unresolved, unlinked_reference_sites(project, names)?.len(), &[symbol]));
    let store = project.graph().store();
    let overrides = load_scan_config(project.root()).overrides;
    let mut not_indexed = stored_not_indexed_counts(store, store, Some(&overrides))? + unheld_paths(project);
    not_indexed.code += size_exceeded_not_indexed_count(store, Some(&overrides), project.root())?;
    judged.add(reason_details(ReasonKind::NotIndexed, not_indexed.code, &[]));
    judged.data_files = not_indexed.data;
    Ok(judged)
}
