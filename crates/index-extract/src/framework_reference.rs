//! A framework reference converted to the extraction result's shared reference model.

use ::resolve_base_model::types::UnresolvedRef;
use shared_model::UnresolvedReference;

pub(crate) fn framework_reference(reference: UnresolvedRef) -> UnresolvedReference {
    // Exhaustive destructuring makes a new resolve field require an explicit conversion decision.
    let UnresolvedRef {
        from_node_id,
        reference_name,
        reference_kind,
        line,
        column,
        file_path,
        language,
        candidates,
        row_id,
        // Resolve's failed-reference parking tail has no shared-model or fork UnresolvedReference field.
        name_tail: _name_tail,
    } = reference;
    UnresolvedReference {
        from_node_id,
        reference_name,
        reference_kind,
        line,
        column,
        file_path: Some(file_path),
        language: Some(language),
        candidates,
        row_id,
    }
}
