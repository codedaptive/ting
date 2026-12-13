//! A scratch folder for one test, removed on drop only after its registered processes have provably exited.
//! Unproved teardown retains the folder and reports its path. Construction, writing, reading and drop live in
//! test_dir_<name>.rs; process ownership is registered separately so path-only construction remains compatible.
use std::path::PathBuf;

/// A folder this test made and owns, at `path`.
pub struct TestDir {
    pub path: PathBuf,
}
