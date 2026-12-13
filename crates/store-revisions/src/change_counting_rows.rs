//! `ChangeCountingRows`: a write transaction's rows that note whether the work changed index content.

use persistence_kit::RowStore;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;

/// The rows `Database::write_transaction` hands its work: every `RowStore` call goes to the inner rows
/// (`change_counting_rows_row_store`), and each write that succeeds and changes index content is noted, so the
/// transaction bumps the content revision only when `changed` says so.
///
/// A content change is: an insert into a content table (`is_content_table`); an upsert that
/// `upsert_changes_content` says changes it (any upsert of an index row; a `files` upsert that differs from the
/// stored row outside the stat columns); an update of at least one row that `update_changes_content` says
/// changes it; a delete of at least one row of a content table. Writes to `project_metadata` never are.
/// `AtomicBool`, not `Cell`, because `RowStore` is `Send + Sync`.
pub struct ChangeCountingRows<'a> {
    pub(crate) inner: &'a dyn RowStore,
    changed: AtomicBool,
}

impl<'a> ChangeCountingRows<'a> {
    /// Wrap `rows`, with no change noted yet.
    pub fn new(rows: &'a dyn RowStore) -> Self {
        Self { inner: rows, changed: AtomicBool::new(false) }
    }

    /// Whether a write through these rows changed index content.
    pub fn changed(&self) -> bool {
        self.changed.load(Ordering::Relaxed)
    }

    /// Note a write that succeeded; `change` says whether it changed index content. A change stays noted.
    pub(crate) fn note(&self, change: bool) {
        if change {
            self.changed.store(true, Ordering::Relaxed);
        }
    }
}
