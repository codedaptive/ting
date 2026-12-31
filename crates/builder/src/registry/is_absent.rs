//! `is_absent`: nothing is at a path (fork 4fdda779 teardown.ts `isAbsent`).

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

pub(crate) fn is_absent(path: &Path) -> bool {
    fs::symlink_metadata(path).is_err_and(|err| matches!(err.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory))
}
