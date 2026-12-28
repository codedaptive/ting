// codechi:test rit
//! Tests of `install_sync_hook_in`: all are integration tests in `mod integration`. Every case but the two that stop
//! before any write (no hooks directory, line break in the path) writes real hook files under a temp folder. The
//! case that replaces a rootless block of its own tree builds its expected block from the `hooks`-private
//! `marker_block` and `root_key`.

mod integration {
    use ::repo_state::git::fake_vcs::FakeVcs;
    use ::repo_state::git::temp_dir;
    use ::shared::PROGRAM_NAME;

    use super::super::hooks_test_support::{read, repo_vcs};
    use super::super::root_key::root_key;
    use super::super::{install_sync_hook_in, GitHookName, DEFAULT_SYNC_HOOKS};

    #[test]
    fn zit_install_replaces_a_rootless_block_of_its_own_tree() {
        let root = temp_dir("install-rootless-block");
        let vcs = repo_vcs(root.to_path_buf());
        let hooks = root.join(".git/hooks");
        std::fs::create_dir_all(&hooks).unwrap();
        std::fs::write(
            hooks.join("post-commit"),
            "#!/bin/sh\n# >>> ccting sync hook >>>\nccting sync\n# <<< ccting sync hook <<<\necho mine\n",
        ).unwrap();
        let result = install_sync_hook_in(&vcs, &root, Some(hooks.clone()), &[GitHookName::PostCommit]);
        assert_eq!(result.installed, vec![GitHookName::PostCommit]);
        assert_eq!(
            read(&hooks.join("post-commit")),
            format!(
                "#!/bin/sh\n{}\n\necho mine\n",
                super::super::marker_block::marker_block(&super::super::root_key::root_key(&root)),
            ),
        );
    }

    #[test]
    fn zit_skips_when_no_hooks_directory_is_available() {
        let root = temp_dir("install-skip");
        let vcs = FakeVcs::default();
        let result = install_sync_hook_in(&vcs, &root, None, &DEFAULT_SYNC_HOOKS);
        assert_eq!(result.skipped.as_deref(), Some("not a git repository"));
        assert_eq!(result.hooks_dir, None);
    }

    #[test]
    fn zit_line_break_is_rejected_before_a_missing_hooks_directory() {
        let root = temp_dir("install-line-break");
        let vcs = FakeVcs::default();
        let result = install_sync_hook_in(&vcs, &root.join("a\nb"), None, &DEFAULT_SYNC_HOOKS);
        assert_eq!(result.skipped.as_deref(), Some("the project path contains a line break"));
        assert!(vcs.calls.borrow().is_empty());
    }

    #[test]
    fn zit_installs_all_default_hooks_executable_invoking_the_program_sync() {
        let root = temp_dir("install-defaults");
        let vcs = repo_vcs(root.to_path_buf());
        let hooks = root.join(".git/hooks");
        let result = install_sync_hook_in(&vcs, &root, Some(hooks.clone()), &DEFAULT_SYNC_HOOKS);
        assert_eq!(result.installed, DEFAULT_SYNC_HOOKS.to_vec());
        assert_eq!(result.hooks_dir, Some(hooks.clone()));
        assert_eq!(result.skipped, None);
        for hook in DEFAULT_SYNC_HOOKS {
            let file = hooks.join(hook.as_str());
            let text = read(&file);
            assert!(text.starts_with("#!/bin/sh\n# >>> ccting sync hook >>>\n"), "{text}");
            assert!(
                text.contains(&format!("( {PROGRAM_NAME} sync '{}' >/dev/null 2>&1 & )", root_key(&root)))
            );
            assert!(text.contains(&format!("command -v {PROGRAM_NAME}")));
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o755);
            }
        }
    }

    #[test]
    fn zit_reinstalling_does_not_duplicate_the_block() {
        let root = temp_dir("install-idempotent");
        let vcs = repo_vcs(root.to_path_buf());
        let hooks = root.join(".git/hooks");
        install_sync_hook_in(&vcs, &root, Some(hooks.clone()), &[GitHookName::PostCommit]);
        let first = read(&hooks.join("post-commit"));
        install_sync_hook_in(&vcs, &root, Some(hooks.clone()), &[GitHookName::PostCommit]);
        let second = read(&hooks.join("post-commit"));
        assert_eq!(first, second);
        assert_eq!(second.matches("# >>> ccting sync hook >>>").count(), 1);
    }

    #[test]
    fn zit_keeps_a_user_hook_and_goes_right_after_its_shebang() {
        let root = temp_dir("install-user");
        let hooks = root.join(".git/hooks");
        std::fs::create_dir_all(&hooks).unwrap();
        std::fs::write(hooks.join("post-merge"), "#!/bin/bash\n\necho user-hook\nexit 0\n").unwrap();
        let vcs = repo_vcs(root.to_path_buf());
        install_sync_hook_in(&vcs, &root, Some(hooks.clone()), &[GitHookName::PostMerge]);
        let text = read(&hooks.join("post-merge"));
        assert!(text.starts_with("#!/bin/bash\n# >>> ccting sync hook >>>\n"), "{text}");
        assert!(text.ends_with("# <<< ccting sync hook <<<\n\necho user-hook\nexit 0\n"), "{text}");

        std::fs::write(
            hooks.join("post-merge"),
            "#!/bin/sh\n# >>> codegraph sync hook >>>\ncodegraph sync\n# <<< codegraph sync hook <<<\n",
        ).unwrap();
        install_sync_hook_in(&vcs, &root, Some(hooks.clone()), &[GitHookName::PostMerge]);
        assert_eq!(
            read(&hooks.join("post-merge")),
            format!("#!/bin/sh\n# >>> ccting sync hook >>>\n# Keeps the Ting index fresh while the live file watcher is off\n# (e.g. WSL2 /mnt drives). Runs in the background so it never blocks git.\n# Managed by ccting; remove with `ccting uninit` or delete this block.\n# ccting-root: {0}\nif command -v ccting >/dev/null 2>&1; then\n  ( ccting sync '{0}' >/dev/null 2>&1 & ) >/dev/null 2>&1\nfi\n# <<< ccting sync hook <<<\n\n# >>> codegraph sync hook >>>\ncodegraph sync\n# <<< codegraph sync hook <<<\n", root_key(&root)),
        );
    }

    #[test]
    fn zit_leaves_a_hook_in_another_language_untouched() {
        let root = temp_dir("install-python");
        let hooks = root.join(".git/hooks");
        std::fs::create_dir_all(&hooks).unwrap();
        std::fs::write(hooks.join("post-commit"), "#!/usr/bin/env python3\nprint('hi')\n").unwrap();
        let vcs = repo_vcs(root.to_path_buf());
        let result =
            install_sync_hook_in(&vcs, &root, Some(hooks.clone()), &[GitHookName::PostCommit, GitHookName::PostMerge]);
        assert_eq!(result.unsupported, vec![GitHookName::PostCommit]);
        assert_eq!(result.installed, vec![GitHookName::PostMerge]);
        assert_eq!(read(&hooks.join("post-commit")), "#!/usr/bin/env python3\nprint('hi')\n");
    }

    #[test]
    fn zit_honours_the_explicit_hooks_path() {
        let root = temp_dir("install-hooks-path");
        let custom = root.join("custom-hooks");
        let vcs = repo_vcs(root.to_path_buf());
        let result = install_sync_hook_in(&vcs, &root, Some(custom.clone()), &[GitHookName::PostCheckout]);
        assert_eq!(result.hooks_dir, Some(custom.clone()));
        assert!(custom.join("post-checkout").exists());
    }
}
