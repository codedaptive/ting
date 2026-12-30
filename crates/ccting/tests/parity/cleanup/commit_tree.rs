//! A tiny local git repository holding the files given, in one commit. Returns the commit's full id.
use std::fs;
use std::path::Path;

use super::git::git;

pub fn commit_tree(dir: &Path, files: &[(&str, &str)]) -> String {
    fs::create_dir_all(dir).unwrap();
    for (rel, text) in files {
        let file = dir.join(rel);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    git(dir, &["init", "--quiet"]);
    git(dir, &["add", "-A"]);
    git(
        dir,
        &[
            "-c",
            "user.name=parity",
            "-c",
            "user.email=parity@localhost",
            "commit",
            "--quiet",
            "-m",
            "fixture",
        ],
    );
    git(dir, &["rev-parse", "HEAD"])
}
