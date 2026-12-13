//! `last_dot_extension`: a path's extension as the fork's language lookups take it.

/// The path from its last `.` on, lowercased (`.ts` for `src/A.TS`), or `None` when it has no `.`. Taken over the
/// whole path, not the file name, exactly as the fork's `filePath.slice(filePath.lastIndexOf('.'))` does, so a dot in
/// a folder name with none in the file name yields `.v2/makefile`, which no map holds.
pub(super) fn last_dot_extension(file_path: &str) -> Option<String> {
    file_path.rfind('.').map(|dot| file_path[dot..].to_lowercase())
}
