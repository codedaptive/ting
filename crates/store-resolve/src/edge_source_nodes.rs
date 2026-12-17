use persistence_kit::RowStore;
use persistence_kit::StoragePredicate;
use shared_model::Edge;
use shared_model::Language;
use shared_model::ReferenceKind;
use shared_model::UnresolvedReference;
use std::collections::HashMap;
use store_connection::Database;
use store_kit::StoreError;
use store_query::ascending;
use store_query::projected;
use store_query::query_mapped;
use store_query::reference_kinds_in;
use store_query::text_eq;
use store_query::text_in_chunks;
use store_row::unresolved_reference_from_row;
use store_row::RowError;
use store_row::SqlValue;

/// Source node id -> (file path, language), for the stored source nodes of `edges`, read with only those three
/// columns, one query per `IN_CHUNK` ids. A source not stored has no entry. Unknown language text is
/// `RowError::UnknownValue`, as in `node_from_row`.
pub(crate) fn edge_source_nodes(
    rows: &dyn RowStore,
    edges: &[(i64, Edge)],
) -> Result<HashMap<String, (String, Language)>, StoreError> {
    let ids: Vec<&str> = edges.iter().map(|(_, edge)| edge.source.as_str()).collect();
    let mut sources = HashMap::new();
    for predicate in text_in_chunks("nodes", "id", &ids) {
        for row in projected(rows, "nodes", &["id", "file_path", "language"], &predicate)? {
            let (Some(SqlValue::Text(id)), Some(SqlValue::Text(file)), Some(SqlValue::Text(language))) =
                (row.get("id"), row.get("file_path"), row.get("language"))
            else {
                continue;
            };
            let language = language
                .parse()
                .map_err(|_| StoreError::Row(RowError::UnknownValue { column: "language", value: language.clone() }))?;
            sources.insert(id.clone(), (file.clone(), language));
        }
    }
    Ok(sources)
}

/// `failed_references_by_full_name`: the failed references with some full names, without their from-nodes.
pub fn failed_references_by_full_name(db: &Database, names: &[&str]) -> Result<Vec<UnresolvedReference>, StoreError> {
    let order = ascending("unresolved_refs", &["reference_name", "id"]);
    let failed = text_eq("unresolved_refs", "status", "failed");
    let mut references = Vec::new();
    for named in text_in_chunks("unresolved_refs", "reference_name", names) {
        let predicate = StoragePredicate::And(vec![named, failed.clone()]);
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

/// `failed_references_by_tail`: the failed references with some name tails, without their from-nodes.
pub fn failed_references_by_tail(db: &Database, tails: &[&str]) -> Result<Vec<UnresolvedReference>, StoreError> {
    let order = ascending("unresolved_refs", &["name_tail", "id"]);
    let failed = text_eq("unresolved_refs", "status", "failed");
    let mut references = Vec::new();
    for named in text_in_chunks("unresolved_refs", "name_tail", tails) {
        let predicate = StoragePredicate::And(vec![named, failed.clone()]);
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

/// `failed_references_from_nodes`: the failed references many nodes hold, of some kinds.
pub fn failed_references_from_nodes(
    db: &Database,
    ids: &[&str],
    kinds: &[ReferenceKind],
) -> Result<Vec<UnresolvedReference>, StoreError> {
    let Some(kinds) = reference_kinds_in(kinds) else {
        return Ok(Vec::new());
    };
    let order = ascending("unresolved_refs", &["from_node_id", "id"]);
    let failed = text_eq("unresolved_refs", "status", "failed");
    let mut references = Vec::new();
    for sources in text_in_chunks("unresolved_refs", "from_node_id", ids) {
        let predicate = StoragePredicate::And(vec![sources, kinds.clone(), failed.clone()]);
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
