//! `failed_refs_over`: fork store.ts `failedRefsNamed`, the failed references naming a candidate, with their
//! from-node's span.

use graph_api::ReferenceReads;
use graph_data::GraphError;

use shared_text::as_strs;
use tool_orphans_model::FailedRef;

/// Every failed unresolved reference whose name tail is one of `names`. The tail is the one the store parks the
/// reference under; the path is the reference's own file, or its from-node's when that is absent or empty.
pub(super) fn failed_refs_over<R: ReferenceReads + ?Sized>(
    reads: &R,
    names: &[String],
    reference_name_tail: fn(&str, Option<&str>) -> String,
) -> Result<Vec<FailedRef>, GraphError> {
    if names.is_empty() {
        return Ok(Vec::new());
    }
    Ok(reads
        .failed_references_named(&as_strs(names))?
        .into_iter()
        .map(|(r, from)| FailedRef {
            name_tail: reference_name_tail(&r.reference_name, Some(r.reference_kind.as_str())),
            reference_kind: r.reference_kind.as_str().to_owned(),
            language: r.language.map_or("", |l| l.as_str()).to_owned(),
            path: r.file_path.filter(|p| !p.is_empty()).unwrap_or_else(|| from.file_path.clone()),
            line: r.line,
            from_node: r.from_node_id,
            reference_name: r.reference_name,
            from_path: from.file_path,
            from_start: from.start_line,
            from_end: from.end_line,
            from_start_column: from.start_column,
            from_end_column: from.end_column,
        })
        .collect())
}
