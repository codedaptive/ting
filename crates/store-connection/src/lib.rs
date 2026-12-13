//! Open an index file, own its connection and recover failed transactions.

mod database;
mod fold_wal;
mod kind;
mod reader;
mod search;
mod transaction;
mod writer;

use database::Connection;
pub use database::Database;
use kind::{require_layer_kind, require_recorded_kind};
use search::mark_search_counts_pending;
pub use search::{NameSubstringIndex, SEARCH_COUNTS_PENDING_KEY};
pub use writer::WRITER_BUSY_TIMEOUT_SECS;
