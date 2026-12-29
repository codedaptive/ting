// codechi:test zit
use std::fs;
use super::held_prefixes_in_folder::held_prefixes_in_folder;
use super::sparse_vcs::SparseVcs;
use crate::temp_dir;
use ::shared::git::default_vcs;
use crate::Vcs;

fn git(top: &std::path::Path, args: &[&str]) {
    let config = ["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"];
    let status = std::process::Command::new("git").args(config).args(args).current_dir(top).status().unwrap();
    assert!(status.success(), "git {args:?}");
}

#[test]
fn held_prefixes_are_strict_descendants_relative_to_the_folder() {
    let top = temp_dir("held-prefixes-in-folder");
    fs::create_dir_all(top.join(".jj/working_copy")).unwrap();
    fs::create_dir_all(top.join("src")).unwrap();
    fs::write(top.join(".jj/working_copy/tree_state"), b"\x1a\x0f\x0a\x07src/lib\x0a\x04docs").unwrap();
    let vcs = SparseVcs { top: top.to_path_buf(), leaves_out: |root, path| default_vcs().sparse_leaves_out(root, path) };
    for (folder, rel, expected) in [
        ("", "src", vec!["src/lib"]),
        ("", "", vec!["src/lib", "docs"]),
        ("", "docs", vec![]),
        ("src", "", vec!["lib"]),
    ] {
        let root = top.join(folder);
        let held = held_prefixes_in_folder(&vcs, &root);
        assert_eq!(held(rel), Some(expected.into_iter().map(str::to_owned).collect()), "{folder}/{rel}");
    }
}

#[test]
fn held_prefixes_are_unavailable_when_sparse_patterns_are_unavailable() {
    let top = temp_dir("held-prefixes-unavailable");
    let vcs = SparseVcs { top: top.to_path_buf(), leaves_out: |_, _| Ok(false) };
    let held = held_prefixes_in_folder(&vcs, &top);
    for rel in ["", "a"] {
        assert_eq!(held(rel), None, "{rel:?}");
    }
}

#[test]
fn failed_top_read_has_no_prefixes_and_does_not_read_membership() {
    use crate::git::fake_vcs::FakeVcs;
    use crate::VcsError;

    let top = temp_dir("held-prefixes-failed-top");
    fs::create_dir_all(top.join(".jj/working_copy")).unwrap();
    fs::write(top.join(".jj/working_copy/tree_state"), b"\x1a\x0f\x0a\x07src/lib\x0a\x04docs").unwrap();
    let vcs = FakeVcs {
        working_copy_root: Box::new(|_| Err(VcsError::Failed("top failed".into()))),
        ..FakeVcs::default()
    };
    let held = held_prefixes_in_folder(&vcs, &top);
    for rel in ["", "src"] {
        assert_eq!(held(rel), None, "{rel:?}");
        assert!(vcs.calls.borrow().iter().all(|(method, _)| ![
            "own_repository", "sparse_patterns", "is_sparse"
        ].contains(method)), "{rel:?}: {:?}", vcs.calls.borrow());
    }
}

#[test]
fn held_prefixes_use_only_successful_git_cone_patterns() {
    let cone = temp_dir("held-prefixes-cone");
    let non_cone = temp_dir("held-prefixes-non-cone");
    let disabled = temp_dir("held-prefixes-disabled");
    let plain = temp_dir("held-prefixes-plain");
    let config_only = temp_dir("held-prefixes-config-only");
    git(&config_only, &["init", "-q"]);
    git(&config_only, &["sparse-checkout", "set", "--cone", "a/b"]);
    for top in [&cone, &non_cone, &disabled] {
        git(top, &["init", "-q"]);
        fs::create_dir_all(top.join("c")).unwrap();
        fs::write(top.join("c/x"), "x").unwrap();
        git(top, &["add", "c/x"]);
        git(top, &["commit", "-q", "-m", "base"]);
    }
    git(&cone, &["sparse-checkout", "set", "--cone", "a/b"]);
    git(&non_cone, &["sparse-checkout", "set", "--no-cone", "/a/b/"]);
    git(&disabled, &["sparse-checkout", "set", "--cone", "a/b"]);
    git(&disabled, &["sparse-checkout", "disable"]);
    let vcs = default_vcs();
    assert!(matches!(vcs.is_sparse(&config_only), Ok(false)));
    assert_eq!(vcs.config_origin(&config_only, "core.sparseCheckout").unwrap().unwrap().value, "true");
    for (label, top, rel, expected) in [
        ("config-only cone root", &config_only, "", Some(vec!["a", "a/b"])),
        ("config-only cone a", &config_only, "a", Some(vec!["a/b"])),
        ("cone root", &cone, "", Some(vec!["a", "a/b"])),
        ("cone a", &cone, "a", Some(vec!["a/b"])),
        ("non-cone", &non_cone, "", None),
        ("disabled", &disabled, "", None),
        ("plain", &plain, "", None),
    ] {
        let held = held_prefixes_in_folder(&vcs, top);
        assert_eq!(held(rel), expected.map(|paths| paths.into_iter().map(str::to_owned).collect()), "{label}");
    }
}
