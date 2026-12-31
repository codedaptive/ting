use ::resolve_base::types::UnresolvedRef;
use ::shared::UnresolvedReference;

pub(crate) fn framework_reference(reference: UnresolvedRef) -> UnresolvedReference {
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
        ..Default::default()
    }
}
