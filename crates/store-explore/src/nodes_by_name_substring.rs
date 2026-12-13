//! `Store::nodes_by_name_substring`: the reader's substring index, with the native LIKE scan as fallback.

use persistence_kit::Column;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use store_connection::Database;
use store_kit::StoreError;
use store_query::text_column;
use store_row::node_from_row;
use store_row::sql_row;
use store_types::NameSubstringMatch;
use store_types::NameSubstringOptions;

/// `nodes_by_name_substring`: the reader's substring index, with the native LIKE scan as fallback.
pub fn nodes_by_name_substring(
    db: &Database,
    substring: &str,
    options: &NameSubstringOptions,
) -> Result<Vec<NameSubstringMatch>, StoreError> {
    if let Some(hits) = crate::indexed_name_substring(db, substring, options)? {
        return Ok(hits);
    }
    let name = || Column::new("nodes", "name");
    let mut terms = vec![StoragePredicate::LikePattern(name(), format!("%{substring}%"), None)];
    if options.exclude_prefix {
        terms.push(StoragePredicate::Not(Box::new(StoragePredicate::LikePattern(
            name(),
            format!("{substring}%"),
            None,
        ))));
    }
    for (column, values) in [
        ("kind", options.kinds.iter().map(ToString::to_string).collect::<Vec<_>>()),
        ("language", options.languages.iter().map(ToString::to_string).collect()),
    ] {
        if !values.is_empty() {
            terms.push(StoragePredicate::In(
                Column::new("nodes", column),
                values.into_iter().map(TypedValue::Text).collect(),
            ));
        }
    }
    // The Kit accepts named columns, not length(name), as ORDER BY. Keep the native LIKE/filter scan and
    // stably sort it here; the unbounded scan preserves equal-length row order before applying LIMIT.
    let rows =
        db.rows().query("nodes", Some(&StoragePredicate::And(terms)), &[], None, None).map_err(StoreError::Kit)?;
    let mut named = Vec::with_capacity(rows.len());
    for row in rows {
        let row = sql_row(row).map_err(StoreError::Row)?;
        // SQLite length(TEXT) counts Unicode scalars and stops at the first NUL, not bytes or UTF-16 units.
        let length = text_column(&row, "name")?.chars().take_while(|c| *c != '\0').count();
        named.push((length, row));
    }
    named.sort_by_key(|(length, _)| *length);
    if options.limit >= 0 {
        named.truncate(usize::try_from(options.limit).unwrap_or(usize::MAX));
    }
    // Decode only retained nodes, as the fork maps its rows after SQL applies LIMIT.
    named
        .into_iter()
        .map(|(_, row)| Ok(NameSubstringMatch { node: node_from_row(&row).map_err(StoreError::Row)?, score: 1.0 }))
        .collect()
}
