// codechi:test zit
use super::held_in_folder;
use super::sparse_vcs::SparseVcs;
use crate::Vcs;
use ::shared::git::default_vcs;
use crate::temp_dir;
use std::fs;

#[test]
fn sparse_set_applies_to_folder_relative_untracked_paths() {
    let top = temp_dir("held-in-folder");
    fs::create_dir_all(top.join(".git/info")).unwrap();
    fs::write(top.join(".git/info/sparse-checkout"), "/*\n!/*/\n/src/\n").unwrap();
    for folder in ["docs", "src"] {
        fs::create_dir(top.join(folder)).unwrap();
        fs::write(top.join(folder).join("local"), "#!/usr/bin/python3").unwrap();
    }
    let vcs = SparseVcs {
        top: top.to_path_buf(),
        leaves_out: |root, path| default_vcs().sparse_leaves_out(root, path),
    };
    for (folder, path, expected) in [
        ("", "docs/local", false),
        ("", "src/local", true),
        ("docs", "local", false),
        ("src", "local", true),
        ("src", "", true),
    ] {
        let held = shareable(held_in_folder(&vcs, &top.join(folder)));
        assert_eq!(held(path) == super::HeldVerdict::Held, expected, "{folder}/{path}");
    }
}

fn shareable<F: Fn(&str) -> super::HeldVerdict + Send + Sync>(held: F) -> F {
    held
}
