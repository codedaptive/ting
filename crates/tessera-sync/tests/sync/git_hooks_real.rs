//! The git sync hooks in real repositories: git's own answer for the hooks folder, `core.hooksPath`, and a
//! linked worktree sharing the main checkout's hooks. ccvcslib's GitVcs bounds each git read: 10 s
//! without progress, 60 s in all.

use std::fs;

use ::index_hooks::install_git_sync_hook_vcs;
use ::index_hooks::is_git_repo_vcs;
use ::index_hooks::is_sync_hook_installed_vcs;
use ::index_hooks::remove_git_sync_hook_vcs;
use ::repo_state_git::GitVcs;
use ::index_hooks::DEFAULT_SYNC_HOOKS;

use crate::support::{git, temp_tree, write};

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("installs_into_the_repos_hooks_and_removes_cleanly", move || {
        let tree = temp_tree("hooks-real");
        git(&tree.root, &["init", "-q"]);
        assert!(is_git_repo_vcs(&GitVcs::default(), &tree.root));
        let result = install_git_sync_hook_vcs(&GitVcs::default(), &tree.root, &DEFAULT_SYNC_HOOKS);
        assert_eq!(result.installed, DEFAULT_SYNC_HOOKS.to_vec());
        assert_eq!(result.hooks_dir, Some(tree.root.join(".git/hooks")));
        assert!(is_sync_hook_installed_vcs(&GitVcs::default(), &tree.root, &DEFAULT_SYNC_HOOKS));
        remove_git_sync_hook_vcs(&GitVcs::default(), &tree.root, &DEFAULT_SYNC_HOOKS);
        assert!(!tree.root.join(".git/hooks/post-commit").exists());
        assert!(!is_sync_hook_installed_vcs(&GitVcs::default(), &tree.root, &DEFAULT_SYNC_HOOKS));
    });

    cases.check("honours_core_hooks_path", move || {
        let tree = temp_tree("hooks-path");
        git(&tree.root, &["init", "-q"]);
        git(&tree.root, &["config", "core.hooksPath", "custom-hooks"]);
        let result = install_git_sync_hook_vcs(&GitVcs::default(), &tree.root, &DEFAULT_SYNC_HOOKS);
        assert_eq!(result.hooks_dir, Some(tree.root.join("custom-hooks")));
        assert!(tree.root.join("custom-hooks/post-merge").exists());
        assert!(!tree.root.join(".git/hooks/post-merge").exists());
    });

    cases.check("a_linked_worktree_uses_the_shared_hooks_folder", move || {
        let tree = temp_tree("hooks-worktree");
        let main = tree.root.join("main");
        fs::create_dir_all(&main).unwrap();
        git(&main, &["init", "-q"]);
        write(&main, "a.rs", "fn a() {}");
        git(&main, &["add", "."]);
        git(&main, &["commit", "-q", "-m", "one"]);
        git(&main, &["worktree", "add", "-q", "../wt"]);
        let wt = tree.root.join("wt");
        let result = install_git_sync_hook_vcs(&GitVcs::default(), &wt, &DEFAULT_SYNC_HOOKS);
        assert_eq!(result.hooks_dir.map(|d| fs::canonicalize(d).unwrap()), Some(main.join(".git/hooks")));
        let text = fs::read_to_string(main.join(".git/hooks/post-commit")).unwrap();
        assert!(text.contains(&format!("# ccting-root: {}\n", wt.display())), "{text}");
    });

    cases.check("outside_a_repository_nothing_is_written", move || {
        let tree = temp_tree("hooks-none");
        assert!(!is_git_repo_vcs(&GitVcs::default(), &tree.root));
        let result = install_git_sync_hook_vcs(&GitVcs::default(), &tree.root, &DEFAULT_SYNC_HOOKS);
        assert_eq!(result.skipped.as_deref(), Some("not a git repository"));
    });
}
