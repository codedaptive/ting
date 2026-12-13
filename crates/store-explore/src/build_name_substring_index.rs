use crate::dominant_file_candidates;
use crate::is_low_value_file;
use crate::NAME_SUBSTRING_KINDS;
use persistence_kit::Column;
use persistence_kit::OrderClause;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use std::collections::HashMap;
use std::sync::Mutex;
use store_connection::Database;
use store_connection::NameSubstringIndex;
use store_kit::StoreError;
use store_types::DominantFileResult;

/// None means a name or key cannot be indexed exactly; SQL remains the authority for that revision.
/// A malformed candidate outside a query's hits must not introduce a new decoding error for that query.
pub(crate) fn build_name_substring_index(store: &Database) -> Result<Option<NameSubstringIndex>, StoreError> {
    let predicate = StoragePredicate::In(
        Column::new("nodes", "kind"),
        NAME_SUBSTRING_KINDS.iter().map(|k| TypedValue::Text((*k).into())).collect(),
    );
    let order: Vec<_> = ["kind", "file_path", "start_line", "id"]
        .iter()
        .map(|c| OrderClause::ascending(Column::new("nodes", *c)))
        .collect();
    let rows = store
        .rows()
        .query_projected("nodes", &["row_id", "id", "kind", "name"], Some(&predicate), &order, None, None)
        .map_err(StoreError::Kit)?;
    let mut index = NameSubstringIndex {
        hay: String::new(),
        starts: Vec::new(),
        groups: Vec::new(),
        entries: Vec::new(),
        orders: Mutex::new(HashMap::new()),
    };
    let mut names = HashMap::new();
    for row in rows {
        let (
            Some(TypedValue::Text(id)),
            Some(TypedValue::Text(kind)),
            Some(TypedValue::Text(name)),
            Some(TypedValue::Int(row_id)),
        ) = (row.values.get("id"), row.values.get("kind"), row.values.get("name"), row.values.get("row_id"))
        else {
            return Ok(None);
        };
        // SQLite LIKE decodes these two noncharacters as U+FFFD, unlike Rust string/regex search.
        // NUL terminates SQLite text matching and is also the haystack separator. Keep all three on SQL.
        if name.contains(['\0', '\u{fffe}', '\u{ffff}']) {
            return Ok(None);
        }
        let folded = name.to_ascii_lowercase();
        let next = names.len();
        let group = *names.entry(folded.clone()).or_insert_with(|| {
            index.starts.push(index.hay.len());
            index.hay.push_str(&folded);
            index.hay.push('\0');
            index.groups.push(Vec::new());
            next
        });
        index.groups[group].push(index.entries.len());
        index.entries.push((id.clone(), kind.clone(), name.chars().count(), *row_id));
    }
    index.starts.push(index.hay.len());
    Ok(Some(index))
}

/// Probe generated flags for 20 ranked paths at a time until two useful files survive. The 20 is a lookup
/// batch size, never a top-N window: tests and generated outputs may outrank both useful files in any number.
pub fn compute_dominant_file(store: &Database) -> Result<Option<DominantFileResult>, StoreError> {
    let ranked = dominant_file_candidates(store.rows().as_ref())?;
    let mut kept = Vec::with_capacity(2);
    'batches: for batch in ranked.chunks(20) {
        let paths: Vec<_> = batch.iter().map(|(path, _)| path.as_str()).collect();
        let generated = crate::generated_paths_among(store, &paths)?;
        for (path, count) in batch {
            if !is_low_value_file(path, &generated) {
                kept.push((path, *count));
                if kept.len() == 2 {
                    break 'batches;
                }
            }
        }
    }
    let Some((path, count)) = kept.first() else {
        return Ok(None);
    };
    // Fewer than 20 internal edges is not a meaningful core, but the runner-up has no floor of its own.
    if *count < 20 {
        return Ok(None);
    }
    Ok(Some(DominantFileResult {
        file_path: (*path).clone(),
        edge_count: *count,
        next_edge_count: kept.get(1).map_or(0, |(_, count)| *count),
    }))
}
