//! A scratch folder for one adapter test: `state/`, `home/`, `repo/`, `out/` and the fake binary under `fake/`.
use std::fs;

use crate::test_dir::TestDir;

use super::fake_bin::fake_bin;

pub fn side_dir(label: &str) -> TestDir {
    let dir = TestDir::new(label);
    for sub in ["state", "home", "repo", "out"] {
        fs::create_dir_all(dir.path.join(sub)).unwrap();
    }
    fake_bin(&dir.path);
    dir
}
