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

#[test]
fn failed_top_read_gives_unknown_without_reading_membership() {
    use crate::git::fake_vcs::FakeVcs;
    use crate::VcsError;
    use std::path::Path;

    let vcs = FakeVcs {
        working_copy_root: Box::new(|_| Err(VcsError::Failed("top failed".into()))),
        ..FakeVcs::default()
    };
    let held = held_in_folder(&vcs, Path::new("/failed-top"));
    for path in ["", "src/a.rs", "docs/"] {
        assert_eq!(held(path), super::HeldVerdict::Unknown, "{path:?}");
        assert!(vcs.calls.borrow().iter().all(|(method, _)| ![
            "own_repository", "is_sparse", "sparse_leaves_out", "tracked_entries"
        ].contains(method)), "{path:?}: {:?}", vcs.calls.borrow());
    }
}

fn shareable<F: Fn(&str) -> super::HeldVerdict + Send + Sync>(held: F) -> F {
    held
}
