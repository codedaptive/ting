//! `has_files_under`: whether an index holds a file below a directory (fork db/queries.ts `hasFilesUnder`).

use ::shared_model::FileRecord;

/// Whether any of `files` has a path starting with `dir/`; a file named `dir` itself is not below it.
pub(crate) fn has_files_under(files: &[FileRecord], dir: &str) -> bool {
    let prefix = format!("{dir}/");
    files.iter().any(|file| file.path.starts_with(&prefix))
}
