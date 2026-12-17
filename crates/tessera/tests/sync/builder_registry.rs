// codechi:test rit
//! Project registry operations against real record files and canonical project roots.

use std::fs;
use std::path::Path;

use ::builder::registry::{
    list_registered_projects, pin_project, register_project, registered_project_of, unpin_project,
    unregister_project, judge_root, RegisterOptions, TeardownVerdict,
};
use crate::support::{git, temp_tree};

#[test]
fn zit_judge_root_chooses_the_worktree() {
    let mut failed = Vec::new();
    for name in ["seeded", "pinned", "dangling-git-file", "linked-git-file"] {
        let result = std::panic::catch_unwind(|| {
            let tree = temp_tree(&format!("judge-root-{name}"));
            let repo = tree.root.join("repo");
            fs::create_dir(&repo).unwrap();
            git(&repo, &["init", "-q"]);
            let root = repo.join("nested");
            let common = root_string(&repo.join(".git"));
            if name == "linked-git-file" {
                git(&repo, &["commit", "--allow-empty", "-q", "-m", "fixture"]);
                git(&repo, &["worktree", "add", "-q", "--detach", "nested"]);
            } else {
                fs::create_dir(&root).unwrap();
            }
            if name == "dangling-git-file" {
                fs::write(root.join(".git"), "gitdir: /nowhere\n").unwrap();
            }
            let options = RegisterOptions {
                seeded: name == "seeded",
                common_dir: (name != "linked-git-file").then_some(common.clone()),
                ..Default::default()
            };
            let mut rec = register_project(&tree.root.join("state"), &root, &options).unwrap();
            if name == "pinned" {
                rec = pin_project(&tree.root.join("state"), &root).unwrap();
            }
            if name == "dangling-git-file" {
                let mut parent = rec.clone();
                parent.root = root_string(&repo);
                assert_eq!(judge_root(&::repo_state::GitVcs::default(), &parent), TeardownVerdict::Live { common_dir: None });
            }
            let expected = match name {
                "seeded" => TeardownVerdict::Gone,
                "pinned" => TeardownVerdict::Live { common_dir: None },
                "dangling-git-file" => TeardownVerdict::Indeterminate,
                "linked-git-file" => TeardownVerdict::Live { common_dir: Some(common) },
                _ => unreachable!(),
            };
            assert_eq!(judge_root(&::repo_state::GitVcs::default(), &rec), expected, "{name}");
        });
        if result.is_err() { failed.push(name); } else { eprintln!("{name}: PASS"); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

fn root_string(root: &Path) -> String {
    fs::canonicalize(root).unwrap().to_string_lossy().into_owned()
}

#[test]
fn zit_register_pin_unpin_list_and_remove_round_trip() {
    let tree = temp_tree("registry-round-trip");
    let state = &tree.root;
    let alpha = state.join("alpha");
    let beta = state.join("beta");
    fs::create_dir_all(&alpha).unwrap();
    fs::create_dir_all(&beta).unwrap();
    fs::write(alpha.join("keep"), "project data").unwrap();
    let first = register_project(state, &alpha, &RegisterOptions {
        common_dir: Some("/repo.git".into()), ..Default::default()
    }).unwrap();
    assert_eq!(first.flags, 0);
    assert_eq!(registered_project_of(state, &alpha), Some(first.clone()));

    let pinned = pin_project(state, &alpha).unwrap();
    assert_eq!(pinned.flags, 1);
    assert_eq!(pinned.common_dir.as_deref(), Some("/repo.git"));
    assert_eq!(pinned.registered_at, first.registered_at);
    assert_eq!(registered_project_of(state, &alpha), Some(pinned));

    let beta_record = pin_project(state, &beta).unwrap();
    assert_eq!(beta_record.root, root_string(&beta));
    assert_eq!(beta_record.flags, 1);
    assert_eq!(beta_record.common_dir, None);
    assert_eq!(beta_record.seed_nonce, None);
    assert!(regex::Regex::new(r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(\.\d+)?Z$").unwrap().is_match(&beta_record.registered_at));
    assert_eq!(list_registered_projects(state).iter().map(|p| p.root.as_str()).collect::<Vec<_>>(),
        [root_string(&alpha), root_string(&beta)]);

    let unpinned = unpin_project(state, &alpha).unwrap().unwrap();
    assert_eq!(unpinned.flags, 0);
    assert_eq!(unpinned.common_dir.as_deref(), Some("/repo.git"));
    assert_eq!(registered_project_of(state, &alpha), Some(unpinned));
    assert!(unregister_project(state, &alpha).unwrap());
    assert!(!unregister_project(state, &alpha).unwrap());
    assert_eq!(registered_project_of(state, &alpha), None);
    assert_eq!(fs::read_to_string(alpha.join("keep")).unwrap(), "project data");
    assert_eq!(registered_project_of(state, &beta), Some(beta_record.clone()));
    assert_eq!(list_registered_projects(state), vec![beta_record]);
}

#[test]
fn zit_reregister_preserves_set_bits_and_registration_time() {
    let tree = temp_tree("registry-reregister");
    let first = pin_project(&tree.root, &tree.root).unwrap();
    let again = register_project(&tree.root, &tree.root, &RegisterOptions::default()).unwrap();
    assert_eq!(again.flags, 1);
    assert_eq!(again.registered_at, first.registered_at);
    let seeded = register_project(&tree.root, &tree.root, &RegisterOptions {
        seeded: true, ..Default::default()
    }).unwrap();
    assert_eq!(seeded.flags, 3);
    let again = register_project(&tree.root, &tree.root, &RegisterOptions::default()).unwrap();
    assert_eq!(again.flags, 3);
    assert_eq!(again.registered_at, first.registered_at);
    assert_eq!(unpin_project(&tree.root, &tree.root).unwrap().unwrap().flags, 2);
    assert_eq!(list_registered_projects(&tree.root).len(), 1);
}

#[test]
fn zit_nonce_replacement_and_pin_unpin_preservation() {
    let tree = temp_tree("registry-nonce");
    let state = &tree.root;
    assert_eq!(register_project(state, state, &RegisterOptions::default()).unwrap().seed_nonce, None);
    let seeded = RegisterOptions { seeded: true, seed_nonce: Some("aaaa".into()), ..Default::default() };
    assert_eq!(register_project(state, state, &seeded).unwrap().seed_nonce.as_deref(), Some("aaaa"));
    let common = RegisterOptions { common_dir: Some("/some/common".into()), ..Default::default() };
    assert_eq!(register_project(state, state, &common).unwrap().seed_nonce.as_deref(), Some("aaaa"));
    let pinned = pin_project(state, state).unwrap();
    assert_eq!(pinned.flags, 3);
    assert_eq!(pinned.common_dir.as_deref(), Some("/some/common"));
    assert_eq!(pinned.seed_nonce.as_deref(), Some("aaaa"));
    let unpinned = unpin_project(state, state).unwrap().unwrap();
    assert_eq!(unpinned.flags, 2);
    assert_eq!(unpinned.common_dir.as_deref(), Some("/some/common"));
    assert_eq!(unpinned.seed_nonce.as_deref(), Some("aaaa"));
    assert_eq!(unpinned.registered_at, pinned.registered_at);
    let replacement = RegisterOptions { seeded: true, seed_nonce: Some("bbbb".into()), ..Default::default() };
    assert_eq!(register_project(state, state, &replacement).unwrap().seed_nonce.as_deref(), Some("bbbb"));
    assert_eq!(registered_project_of(state, state).unwrap().seed_nonce.as_deref(), Some("bbbb"));
}

#[cfg(unix)]
#[test]
fn zit_symlink_and_canonical_spelling_share_one_record() {
    let tree = temp_tree("registry-symlink");
    let root = tree.root.join("project");
    let link = tree.root.join("alias");
    fs::create_dir(&root).unwrap();
    std::os::unix::fs::symlink(&root, &link).unwrap();
    let pinned = pin_project(&tree.root, &link).unwrap();
    assert_eq!(pinned.root, root_string(&root));
    assert_eq!(pinned.flags, 1);
    assert_eq!(registered_project_of(&tree.root, &root), Some(pinned));
    assert_eq!(unpin_project(&tree.root, &link).unwrap().unwrap().flags, 0);
    assert_eq!(registered_project_of(&tree.root, &root).unwrap().flags, 0);
    assert_eq!(list_registered_projects(&tree.root).len(), 1);
    assert!(unregister_project(&tree.root, &link).unwrap());
    assert_eq!(registered_project_of(&tree.root, &root), None);
    assert!(root.is_dir());
}
