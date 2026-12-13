//! `ChangeStatus::as_str`: the status's name in a report.

use crate::ChangeStatus;

impl ChangeStatus {
    /// The status as the report prints it.
    pub fn as_str(self) -> &'static str {
        match self {
            ChangeStatus::Added => "added",
            ChangeStatus::Modified => "modified",
            ChangeStatus::Deleted => "deleted",
            ChangeStatus::Renamed => "renamed",
        }
    }
}
