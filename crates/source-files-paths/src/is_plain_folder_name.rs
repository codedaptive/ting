//! `is_plain_folder_name`: whether a configured index folder name is one folder's name, not a path.

/// A plain folder name: not empty, no `/` or `\`, and not `.` or `..`. Only such a name can be the index folder; any
/// other `CCTING_DIR` value falls back to `.ccting`.
pub(crate) fn is_plain_folder_name(folder: &str) -> bool {
    !folder.is_empty() && !folder.contains(['/', '\\']) && folder != "." && folder != ".."
}
