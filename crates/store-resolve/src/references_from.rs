use persistence_kit::StoragePredicate;
use shared_model::ReferenceKind;
use shared_model::UnresolvedReference;
use store_connection::Database;
use store_kit::StoreError;
use store_query::ascending;
use store_query::query_mapped;
use store_query::reference_kinds_in;
use store_query::text_eq;
use store_query::text_in_chunks;
use store_row::unresolved_reference_from_row;

/// `references_from`: the references one node holds, of some kinds.
pub fn references_from(
    db: &Database,
    node_id: &str,
    kinds: &[ReferenceKind],
) -> Result<Vec<UnresolvedReference>, StoreError> {
    let Some(kinds) = reference_kinds_in(kinds) else {
        return Ok(Vec::new());
    };
    let predicate = StoragePredicate::And(vec![text_eq("unresolved_refs", "from_node_id", node_id), kinds]);
    let order = ascending("unresolved_refs", &["reference_name", "id"]);
    query_mapped(db.rows().as_ref(), "unresolved_refs", Some(&predicate), &order, None, unresolved_reference_from_row)
}

/// `references_from_nodes`: the references many nodes hold, of some kinds.
pub fn references_from_nodes(
    db: &Database,
    ids: &[&str],
    kinds: &[ReferenceKind],
) -> Result<Vec<UnresolvedReference>, StoreError> {
    let Some(kinds) = reference_kinds_in(kinds) else {
        return Ok(Vec::new());
    };
    let order = ascending("unresolved_refs", &["from_node_id", "reference_name", "id"]);
    let mut references = Vec::new();
    for sources in text_in_chunks("unresolved_refs", "from_node_id", ids) {
        let predicate = StoragePredicate::And(vec![sources, kinds.clone()]);
        references.extend(query_mapped(
            db.rows().as_ref(),
            "unresolved_refs",
            Some(&predicate),
            &order,
            None,
            unresolved_reference_from_row,
        )?);
    }
    Ok(references)
}
