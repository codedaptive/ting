//! Record committed changes and distinguish stat refreshes from content changes.

mod change_counting_rows;
pub use change_counting_rows::ChangeCountingRows;
mod mutations;
mod transaction;
pub use transaction::in_transaction;
use transaction::{is_content_table, update_changes_content, upsert_changes_content};
mod counters;
pub use counters::{
    bump_counter, bump_revision, now_millis, read_counter, read_revision, CONTENT_REVISION_KEY, REVISION_KEY,
};
