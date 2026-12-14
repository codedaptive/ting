mod added;
mod evidence;
mod exclusions;
mod mentions;
mod uses;

use tool_support_diff::{ChangeStatus, ChangedFile, LineRange};

/// A changed file with readable inclusive line ranges.
fn file(path: &str, status: ChangeStatus, ranges: &[(u32, u32)]) -> ChangedFile {
    ChangedFile { path: path.into(), status, old_path: None, ranges: ranges.iter().map(|&(start, end)| LineRange { start, end, deletion: false }).collect(), hunks: vec![], ranges_unread: false }
}
