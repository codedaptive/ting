use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_judge_root_chooses_the_worktree", move || {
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
                    assert_eq!(judge_root(&::repo_state_git::GitVcs::default(), &parent), TeardownVerdict::Live { common_dir: None });
                }
                let expected = match name {
                    "seeded" => TeardownVerdict::Gone,
                    "pinned" => TeardownVerdict::Live { common_dir: None },
                    "dangling-git-file" => TeardownVerdict::Indeterminate,
                    "linked-git-file" => TeardownVerdict::Live { common_dir: Some(common) },
                    _ => unreachable!(),
                };
                assert_eq!(judge_root(&::repo_state_git::GitVcs::default(), &rec), expected, "{name}");
            });
            if result.is_err() { failed.push(name); } else { eprintln!("{name}: PASS"); }
        }
        assert!(failed.is_empty(), "failed rows: {failed:?}");
    });

    cases.check("zit_register_pin_unpin_list_and_remove_round_trip", move || {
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
    });
}
