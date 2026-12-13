//! Reading a writer record.

use super::{is_foreign_lock_record, WriterLockInfo};
use std::path::Path;

/// The writer record in `raw`, or None when JSON deserialization as `WriterLockInfo` fails.
/// With `project_root`, a record foreign to that project
/// (`is_foreign_lock_record`) is None too, so callers see no holder.
pub fn decode_writer_lock(raw: &str, project_root: Option<&Path>) -> Option<WriterLockInfo> {
    let info: WriterLockInfo = serde_json::from_str(raw.trim()).ok()?;
    match project_root {
        Some(root) if is_foreign_lock_record(&info, root) => None,
        _ => Some(info),
    }
}
