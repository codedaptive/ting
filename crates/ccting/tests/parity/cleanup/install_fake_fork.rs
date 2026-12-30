//! A fake fork checkout: its CLI is `dist/bin/codegraph.js`, the file tool/fork.sh runs.
use std::fs;
use std::path::Path;

pub fn install_fake_fork(fork: &Path) {
    fs::create_dir_all(fork.join("dist/bin")).unwrap();
    fs::write(
        fork.join("dist/bin/codegraph.js"),
        include_str!("fixtures/fake_codegraph.js"),
    )
    .unwrap();
}
