use crate::segmentable_names_after;
use persistence_kit::RowStore;
use persistence_kit::StorageError;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashSet;
use store_connection::Database;
use store_kit::StoreError;
use store_query::insert_or_ignore;
use store_query::projected;
use store_query::text_column;
use store_query::text_in_chunks;

/// True when some name gives a segment (`split_identifier_segments` is non-empty). A heal opens a page's write
/// transaction, and calls its `before_write`, only when this holds for the page: `insert_name_segments` writes nothing
/// for a name with no segment, so such a page would write nothing and still move the revision.
pub fn any_name_has_segment<'a>(names: impl IntoIterator<Item = &'a str>) -> bool {
    names.into_iter().any(|name| !name_segments::split_identifier_segments(name).is_empty())
}

/// `clear_name_segment_vocab`: empty the segment vocabulary.
pub fn clear_name_segment_vocab(db: &Database) -> Result<(), StoreError> {
    db.write_transaction(|rows| {
        rows.delete("name_segment_vocab", &StoragePredicate::IsTrue).map_err(StoreError::Kit)?;
        Ok(())
    })
}

/// Delete from `rows` every `name_segment_vocab` row whose name is not in `carried`. The Kit has no subquery, so the
/// vocabulary's names are read and compared here, and the missing names deleted with chunked `IN` lists
/// (`text_in_chunks`). The caller runs it inside its write transaction.
pub fn delete_uncarried_vocab_names(rows: &dyn RowStore, carried: &HashSet<&str>) -> Result<(), StoreError> {
    let vocab = projected(rows, "name_segment_vocab", &["name"], &StoragePredicate::IsTrue)?;
    let names = vocab.iter().map(|row| text_column(row, "name")).collect::<Result<BTreeSet<_>, _>>()?;
    let missing: Vec<&str> = names.into_iter().filter(|name| !carried.contains(name)).collect();
    for predicate in text_in_chunks("name_segment_vocab", "name", &missing) {
        rows.delete("name_segment_vocab", &predicate).map_err(StoreError::Kit)?;
    }
    Ok(())
}

/// Node rows per rebuild page (at most this many distinct names; fewer when names repeat), each page's names written in
/// one transaction (none for a page where no name gives a segment), which keeps each hold on SQLite's write lock short
/// for readers. The fork pages 2000 distinct names (`BATCH` in `rebuildNameSegmentVocab`, index.ts), which the Kit
/// cannot express without DISTINCT; the rows written are the same.
const REBUILD_PAGE: usize = 2000;

/// Fill an empty segment vocabulary from graph names, calling the hook before the first write.
pub fn heal_segment_vocab_if_empty_before(
    db: &Database,
    before_write: impl FnOnce() -> Result<(), StoreError>,
) -> Result<bool, StoreError> {
    if !crate::is_name_segment_vocab_empty(db).unwrap_or(false) {
        return Ok(true);
    }
    if db.rows().count("nodes", None).map_err(StoreError::Kit)? == 0 {
        return Ok(false);
    }
    if db.writable {
        rebuild(db, before_write)?;
    } else {
        let writer = Database::open_writer(db.path())?;
        let rebuilt = rebuild(&writer, before_write);
        let closed = writer.close();
        rebuilt.and(closed)?;
    }
    Ok(true)
}

/// Write the segments of every distinct segmentable node name through `writer`, one transaction per page where a
/// name gives a segment, calling `before_write` once before the first.
fn rebuild(writer: &Database, before_write: impl FnOnce() -> Result<(), StoreError>) -> Result<(), StoreError> {
    let mut before_write = Some(before_write);
    let mut after: Option<String> = None;
    loop {
        let names = segmentable_names_after(writer.rows().as_ref(), after.as_deref(), REBUILD_PAGE)?;
        let Some(last) = names.last() else { return Ok(()) };
        if any_name_has_segment(names.iter().map(String::as_str)) {
            if let Some(f) = before_write.take() {
                f()?;
            }
            writer.write_transaction(|rows| names.iter().try_for_each(|name| insert_name_segments(rows, name)))?;
        }
        after = Some(last.clone());
    }
}

/// One `name_segment_vocab` row per segment `split_identifier_segments` gives for `name`, on `rows` (the caller's
/// transaction), each kept once: a pair already stored is left as it is (`insert_or_ignore`, the fork's
/// `INSERT OR IGNORE`, queries.ts:853). A name with no segments writes nothing. Which kinds of node get here is the
/// caller's question (`is_segmentable_kind`).
pub fn insert_name_segments(rows: &dyn RowStore, name: &str) -> Result<(), StoreError> {
    for segment in name_segments::split_identifier_segments(name) {
        let values = BTreeMap::from([
            ("segment".to_string(), TypedValue::Text(segment)),
            ("name".to_string(), TypedValue::Text(name.to_string())),
        ]);
        insert_or_ignore(rows, "name_segment_vocab", values)?;
    }
    Ok(())
}

/// `is_name_segment_vocab_empty`: whether the segment vocabulary has no rows.
pub fn is_name_segment_vocab_empty(db: &Database) -> Result<bool, StoreError> {
    match db.rows().query_projected("name_segment_vocab", &["segment"], None, &[], Some(1), None) {
        Ok(found) => Ok(found.is_empty()),
        Err(StorageError::BackendError { underlying }) if underlying.contains("no such table") => Ok(true),
        Err(err) => Err(StoreError::Kit(err)),
    }
}
