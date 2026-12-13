use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("lists_worktrees_and_picks_the_nearest_indexed_sibling", move || {
        let tree = temp_tree("worktree-real");
        let main = tree.root.join("main");
        fs::create_dir_all(&main).unwrap();
        git(&main, &["init", "-q"]);
        for n in 1..=3 {
            write(&main, "a.rs", &format!("fn a() {{ {n} }}"));
            git(&main, &["add", "."]);
            git(&main, &["commit", "-q", "-m", &format!("c{n}")]);
        }
        git(&main, &["worktree", "add", "-q", "--detach", "../near", "HEAD~1"]);
        git(&main, &["worktree", "add", "-q", "--detach", "../far", "HEAD~2"]);
        git(&main, &["worktree", "add", "-q", "--detach", "../new", "HEAD"]);
        let entries = list_git_worktrees(&GitVcs::default(), &main).unwrap();
        let paths: Vec<_> = entries.iter().map(|e| e.path.clone()).collect();
        // git lists the main checkout first, then the linked worktrees in its own order (by name).
        assert_eq!(paths, [main.clone(), tree.root.join("far"), tree.root.join("near"), tree.root.join("new")]);
        assert!(entries.iter().all(|e| e.head.as_ref().is_some_and(|h| h.len() == 40)));
        assert_eq!(git_common_dir(&GitVcs::default(), &tree.root.join("new")), Some(main.join(".git")));
        assert_eq!(git_worktree_root(&GitVcs::default(), &tree.root.join("near")), Some(tree.root.join("near")));

        let siblings: Vec<SiblingIndex> = entries
            .iter()
            .map(|e| SiblingIndex { worktree: e.path.clone(), commit: e.head.clone(), indexed: e.path != main })
            .collect();
        let distance = GitCommitDistance { vcs: &GitVcs::default(), dir: main.clone() };
        let picked = pick_nearest_indexed_sibling(&tree.root.join("new"), &siblings, &distance);
        assert_eq!(picked, Some(tree.root.join("near")), "main is nearer still but has no index");
    });

    cases.check("a_borrowed_index_is_flagged_and_a_nested_clone_is_not", move || {
        println!("[worktree_real trace] env before fixture: {}", git_env_presence());
        let tree = temp_tree("worktree-borrowed");
        let main = tree.root.clone();
        git(&main, &["init", "-q"]);
        write(&main, "a.rs", "fn a() {}");
        git(&main, &["add", "."]);
        git(&main, &["commit", "-q", "-m", "one"]);
        git(&main, &["worktree", "add", "-q", ".claude/worktrees/x"]);
        let wt = main.join(".claude/worktrees/x");
        println!("[worktree_real trace] env after setup: {}", git_env_presence());
        let recorder = RecordingVcs::default();
        recorder.enter("borrowed_detect");
        let detected = detect_worktree_index_mismatch(&recorder, &wt, &main);
        recorder.print_trace("borrowed_detect");
        let mismatch = detected.expect("borrowed");
        assert_eq!((mismatch.worktree_root, mismatch.index_root), (wt.clone(), main.clone()));

        let clone = main.join("vendor/lib");
        fs::create_dir_all(&clone).unwrap();
        git(&clone, &["init", "-q"]);
        recorder.enter("clone_detect");
        let clone_mismatch = detect_worktree_index_mismatch(&recorder, &clone, &main);
        recorder.print_trace("clone_detect");
        assert_eq!(clone_mismatch, None);
        recorder.enter("clone_nested");
        let nested_found = nested_repository_below(&recorder, &clone.join("src/x.rs"), &main);
        recorder.print_trace("clone_nested");
        let nested = nested_found.expect("nested");
        assert_eq!(nested.rel_path, "vendor/lib");
        recorder.enter("worktree_nested");
        let worktree_nested = nested_repository_below(&recorder, &wt, &main);
        recorder.print_trace("worktree_nested");
        assert_eq!(worktree_nested, None, "a linked worktree is the same repository");
    });
}
