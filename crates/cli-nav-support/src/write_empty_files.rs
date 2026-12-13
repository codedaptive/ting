//! Writes recorded files empty under a test project's root, for tests of answers built from a real index.
//! An answer lists a recorded file as `Stale:` when the file on disk fails rule 33's hash test against its record; a
//! recorded file written empty with a record of the empty text's hash (`empty_file_record`) matches it, so a fixture
//! built from these gives the same answer whether or not a recorded file missing from disk also counts as stale.
//! The files are written apart from the records because each test builds its own project and only then has a root.

use ::shared::FileRecord;
use std::path::Path;

/// Writes each of `records` as an empty file under `root`, making its folders.
pub fn write_empty_files(root: &Path, records: &[FileRecord]) {
    for record in records {
        let path = root.join(&record.path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "").unwrap();
    }
}
