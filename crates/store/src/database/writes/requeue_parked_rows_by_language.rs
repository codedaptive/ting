use std::collections::{BTreeSet, HashSet};
use std::sync::atomic::AtomicBool;

use persistence_kit::{RowStore, StoragePredicate};

use ::shared::Language;
use super::projected_parked_matches::projected_parked_matches;
use super::requeue_matched_rows::requeue_matched_rows;
use super::StopOutcome;
use crate::database::base::StoreError;
use crate::database::query::text_column::text_column;
use crate::database::query::text_eq::text_eq;

pub(in crate::database) fn requeue_parked_rows_by_language(
    rows: &dyn RowStore,
    language: Language,
    segments: Option<&[&str]>,
    stop: Option<&AtomicBool>,
    on_match: impl Fn(&StoragePredicate) -> Result<(), StoreError>,
) -> Result<StopOutcome<(usize, BTreeSet<String>)>, StoreError> {
    let wanted = segments.map(|parts| parts.iter().copied().collect::<HashSet<_>>());
    if wanted.as_ref().is_some_and(HashSet::is_empty) {
        return Ok(StopOutcome { value: (0, BTreeSet::new()), stopped: false });
    }
    let predicate = StoragePredicate::And(vec![
        text_eq("unresolved_refs", "status", "failed"),
        text_eq("unresolved_refs", "language", language.as_str()),
    ]);
    let matches = projected_parked_matches(rows, &predicate, &["id", "reference_name", "file_path"], |row| {
        let name = text_column(row, "reference_name")?;
        Ok(wanted.as_ref().map_or(true, |parts| name.split('.').any(|part| parts.contains(part))))
    })?;
    requeue_matched_rows(rows, matches, stop, on_match)
}
