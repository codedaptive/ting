// codechi:test zit
use super::held_in_working_copy;
use super::sparse_vcs::{ConfigOnlyVcs, SparseVcs};
use crate::temp_dir;
use ::shared::git::default_vcs;
use std::fs;

#[test]
fn unread_tracked_entries_make_the_working_copy_verdict_unknown() {
    let vcs = default_vcs();
    let root = temp_dir("held-unread-tracked-entries");
    fs::write(root.join("tracked.rs"), "").unwrap();
    for args in [
        &["init", "-q", "--object-format=sha1"][..],
        &["add", "tracked.rs"],
        &["update-index", "--skip-worktree", "tracked.rs"],
    ] {
        assert!(std::process::Command::new("git").args(args).current_dir(&root).status().unwrap().success());
    }
    fs::create_dir_all(root.join(".git/info")).unwrap();
    fs::write(root.join(".git/info/sparse-checkout"), "/*\n").unwrap();
    let index_path = root.join(".git/index");
    let mut index = fs::read(&index_path).unwrap();
    let sha1_start = index.len() - 20;
    let unsupported_required_extension = *b"test\0\0\0\0";
    index.splice(sha1_start..sha1_start, unsupported_required_extension);
    fs::write(index_path, index).unwrap();
    assert_eq!(crate::git_worktree_root(&vcs, &root).as_deref(), Some(root.as_path()));
    assert!(matches!(crate::Vcs::is_sparse(&vcs, &root), Ok(true)));
    assert!(crate::Vcs::tracked_entries(&vcs, &root).is_err());
    assert!(matches!(crate::Vcs::sparse_leaves_out(&vcs, &root, "tracked.rs"), Ok(false)));
    let held = super::held_verdict_in_working_copy(&vcs, &root);
    for path in ["tracked.rs", "folder/file.rs"] {
        assert_eq!(held(path), super::HeldVerdict::Unknown, "{path}");
    }
}

#[test]
fn held_in_working_copy_uses_the_injected_sparse_set() {
    let root = temp_dir("injected-sparse");
    let vcs = SparseVcs {
        top: root.to_path_buf(),
        leaves_out: |_, path| Ok(path == "hidden.py"),
    };
    let held = held_in_working_copy(&vcs, &root);
    for (path, expected) in [("hidden.py", false), ("visible.py", true)] {
        assert_eq!(held(path), expected, "{path}");
    }
}

#[test]
fn config_only_sparse_checkout_gives_held_verdicts() {
    let root = temp_dir("git-config-only-held");
    let vcs = ConfigOnlyVcs {
        top: root.to_path_buf(),
        leaves_out: |_, path| Ok(path.starts_with("docs/")),
    };
    let held = super::held_verdict_in_working_copy(&vcs, &root);
    for (path, expected) in [
        ("docs/file.rs", super::HeldVerdict::NotHeld),
        ("src/file.rs", super::HeldVerdict::Held),
    ] {
        assert_eq!(held(path), expected, "{path}");
    }
}

#[test]
fn git_sparse_set_applies_to_untracked_files_and_folders() {
    let vcs = default_vcs();
    let root = temp_dir("git-held");
    assert!(std::process::Command::new("git").args(["init", "-q"]).current_dir(&root).status().unwrap().success());
    fs::create_dir(root.join("docs")).unwrap();
    fs::write(root.join("docs/local"), "#!/usr/bin/python3").unwrap();
    fs::write(root.join("docs/tracked"), "tracked").unwrap();
    assert!(std::process::Command::new("git").args(["add", "docs/tracked"]).current_dir(&root).status().unwrap().success());
    fs::write(root.join(".git/info/sparse-checkout"), "/*\n!/*/\n/src/\n").unwrap();
    assert!(held_in_working_copy(&vcs, &root)("docs/local"));
    assert!(std::process::Command::new("git")
        .args(["update-index", "--skip-worktree", "docs/tracked"])
        .current_dir(&root)
        .status()
        .unwrap()
        .success());
    let held = held_in_working_copy(&vcs, &root);
    for (path, expected) in [
        ("docs/local", false),
        ("src/a.rs", true),
        ("src/", true),
        ("docs", false),
        ("docs/", false),
        ("top.rs", true),
    ] {
        assert_eq!(held(path), expected, "{path}");
    }
}

#[test]
fn jj_sparse_set_holds_only_matching_components() {
    let vcs = default_vcs();
    let root = temp_dir("jj-held");
    fs::create_dir_all(root.join(".jj/working_copy")).unwrap();
    fs::write(root.join(".jj/working_copy/tree_state"), b"\x1a\x06\x0a\x04src/").unwrap();
    let held = held_in_working_copy(&vcs, &root);
    for (path, expected) in [("", false), ("src/a.rs", true), ("src", true), ("docs/x", false), ("docs", false)] {
        assert_eq!(held(path), expected, "{path}");
    }
}

#[test]
fn counts_the_paths_no_prefix_holds() {
    let paths = ["inside", "inside/a.rs", "inside/deep/b.rs", "insider/a.rs", "outside/c.rs", "top.rs"];
    let rows: [(&str, &[&str], usize); 7] = [
        ("the whole repository", &[""], 0),
        ("no prefixes", &[], 6),
        ("a folder by whole components", &["inside"], 3),
        ("a file prefix", &["top.rs"], 5),
        ("two folders", &["inside", "outside"], 2),
        ("nested prefixes", &["inside", "inside/deep"], 3),
        ("only the nested one", &["inside/deep"], 5),
    ];
    let vcs = default_vcs();
    let root = temp_dir("jj-prefixes");
    fs::create_dir_all(root.join(".jj/working_copy")).unwrap();
    for (case, prefixes, expected) in rows {
        let mut bytes = vec![0x1a, 0];
        for prefix in prefixes {
            bytes.extend([0x0a, u8::try_from(prefix.len()).unwrap()]);
            bytes.extend(prefix.as_bytes());
        }
        bytes[1] = u8::try_from(bytes.len() - 2).unwrap();
        fs::write(root.join(".jj/working_copy/tree_state"), bytes).unwrap();
        let held = held_in_working_copy(&vcs, &root);
        assert_eq!(paths.iter().filter(|path| !held(path)).count(), expected, "{case}");
    }
}

#[test]
fn a_folder_with_no_repository_of_its_own_holds_every_path() {
    let vcs = default_vcs();
    let root = temp_dir("held-plain-folder");
    fs::create_dir_all(root.join("docs")).unwrap();
    fs::write(root.join("docs/local.py"), "#!/usr/bin/env python3\n").unwrap();
    let held = held_in_working_copy(&vcs, &root);
    for path in ["", "docs", "docs/local.py", "top.rs"] {
        assert!(held(path), "{path}");
    }
}
