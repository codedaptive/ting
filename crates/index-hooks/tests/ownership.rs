//! Test support for the hook tests: a `FakeVcs` whose working-copy root is `toplevel` (`repo_vcs`), and `read` for
//! a hook file's text.

use index_hooks::*;
use repo_state::git::temp_dir;
use shared::PROGRAM_NAME;
use std::path::{Path, PathBuf};

/// A fake whose working-copy root is `toplevel`.
fn repo_vcs(toplevel: PathBuf) -> ::repo_state::git::fake_vcs::FakeVcs {
    ::repo_state::git::fake_vcs::FakeVcs {
        working_copy_root: Box::new(move |cwd| {
            if cwd.starts_with(&toplevel) {
                Ok(toplevel.clone())
            } else {
                Err(::repo_state::VcsError::NotAWorkingCopy)
            }
        }),
        ..::repo_state::git::fake_vcs::FakeVcs::default()
    }
}

/// The hook file's text.
fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap()
}

#[test]
fn default_sync_hooks_are_executable_and_install_idempotently() {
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
        assert!(text.contains(&format!("( {PROGRAM_NAME} sync '{}' >/dev/null 2>&1 & )", root.display())));
        assert!(text.contains(&format!("command -v {PROGRAM_NAME}")));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o755);
        }
    }

    let first = read(&hooks.join("post-commit"));
    install_sync_hook_in(&vcs, &root, Some(hooks.clone()), &[GitHookName::PostCommit]);
    let second = read(&hooks.join("post-commit"));
    assert_eq!(first, second);
    assert_eq!(second.matches("# >>> ccting sync hook >>>").count(), 1);
}

#[test]
fn leaves_a_hook_in_another_language_untouched() {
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
fn keeps_user_content_when_the_hook_is_shared() {
    let root = temp_dir("remove-shared");
    let hooks = root.join(".git/hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    std::fs::write(hooks.join("post-commit"), "#!/bin/sh\necho mine\n").unwrap();
    let vcs = repo_vcs(root.to_path_buf());
    install_sync_hook_in(&vcs, &root, Some(hooks.clone()), &[GitHookName::PostCommit]);
    remove_sync_hook_in(&vcs, &root, Some(hooks.clone()), &[GitHookName::PostCommit]);
    assert_eq!(read(&hooks.join("post-commit")), "#!/bin/sh\necho mine\n");

    for (input, expected) in [
        (
            format!("#!/bin/sh\n# >>> ccting sync hook >>>\nccting sync\n# <<< ccting sync hook <<<\n\n# >>> codegraph sync hook >>>\n# codegraph-root: {}\ncodegraph sync\n# <<< codegraph sync hook <<<\n", root.display()),
            format!("#!/bin/sh\n# >>> codegraph sync hook >>>\n# codegraph-root: {}\ncodegraph sync\n# <<< codegraph sync hook <<<\n", root.display()),
        ),
        (
            "#!/bin/sh\n# >>> ccting sync hook >>>\nccting sync\n# <<< ccting sync hook <<<\n\n# >>> codegraph sync hook >>>\ncodegraph sync\n# <<< codegraph sync hook <<<\n".to_string(),
            "#!/bin/sh\n# >>> codegraph sync hook >>>\ncodegraph sync\n# <<< codegraph sync hook <<<\n".to_string(),
        ),
    ] {
        std::fs::write(hooks.join("post-commit"), input).unwrap();
        remove_sync_hook_in(&vcs, &root, Some(hooks.clone()), &[GitHookName::PostCommit]);
        assert_eq!(read(&hooks.join("post-commit")), expected);
    }

    let top = root;
    std::fs::write(hooks.join("post-commit"), "#!/bin/sh\necho mine\n").unwrap();
    let app = top.join("packages/app");
    std::fs::create_dir_all(&app).unwrap();
    let vcs = repo_vcs(top.to_path_buf());
    let hooks = top.join(".git/hooks");
    install_sync_hook_in(&vcs, &top, Some(hooks.clone()), &[GitHookName::PostCommit]);
    install_sync_hook_in(&vcs, &app, Some(hooks.clone()), &[GitHookName::PostCommit]);
    let file = hooks.join("post-commit");
    assert_eq!(read(&file).matches("# >>> ccting sync hook >>>").count(), 2);
    let result = remove_sync_hook_in(&vcs, &app, Some(hooks), &[GitHookName::PostCommit]);
    assert_eq!(result.installed, vec![GitHookName::PostCommit]);
    let text = read(&file);
    assert_eq!(text.matches("# >>> ccting sync hook >>>").count(), 1);
    assert!(text.contains("echo mine"));
    assert!(text.contains(&format!("# ccting-root: {}\n", top.display())));
    assert!(!text.contains(&format!("# ccting-root: {}\n", app.display())));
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
        format!("#!/bin/sh\n# >>> ccting sync hook >>>\n# Keeps the Ting index fresh while the live file watcher is off\n# (e.g. WSL2 /mnt drives). Runs in the background so it never blocks git.\n# Managed by ccting; remove with `ccting uninit` or delete this block.\n# ccting-root: {0}\nif command -v ccting >/dev/null 2>&1; then\n  ( ccting sync '{0}' >/dev/null 2>&1 & ) >/dev/null 2>&1\nfi\n# <<< ccting sync hook <<<\n\n# >>> codegraph sync hook >>>\ncodegraph sync\n# <<< codegraph sync hook <<<\n", root.display()),
    );
}

#[test]
fn zit_line_break_is_rejected_before_a_missing_hooks_directory() {
    let root = temp_dir("install-line-break");
    let vcs = repo_state::git::fake_vcs::FakeVcs::default();
    let result = install_sync_hook_in(&vcs, &root.join("a\nb"), None, &DEFAULT_SYNC_HOOKS);
    assert_eq!(result.skipped.as_deref(), Some("the project path contains a line break"));
    assert!(vcs.calls.borrow().is_empty());
}
