// codechi:test rit
use super::hooks_test_support::repo_vcs;
use super::{install_sync_hook_in, sync_hook_installed_in, GitHookName, DEFAULT_SYNC_HOOKS};
use ::repo_state::git::temp_dir;
use ::repo_state::git::fake_vcs::FakeVcs;

#[test]
fn reports_its_own_install_and_not_another_roots() {
    let top = temp_dir("installed-roots");
    let app = top.join("packages/app");
    std::fs::create_dir_all(&app).unwrap();
    let vcs = repo_vcs(top.to_path_buf());
    let top_hooks = top.join(".git/hooks");
    let app_hooks = app.join(".git/hooks");
    assert!(!sync_hook_installed_in(&vcs, &top, Some(top_hooks.clone()), &DEFAULT_SYNC_HOOKS));
    install_sync_hook_in(&vcs, &app, Some(app_hooks.clone()), &[GitHookName::PostMerge]);
    assert!(sync_hook_installed_in(&vcs, &app, Some(app_hooks.clone()), &DEFAULT_SYNC_HOOKS));
    assert!(!sync_hook_installed_in(&vcs, &app, Some(app_hooks), &[GitHookName::PostCommit]));
    install_sync_hook_in(&vcs, &app, Some(top_hooks.clone()), &[GitHookName::PostCommit]);
    assert!(!sync_hook_installed_in(&vcs, &top, Some(top_hooks), &DEFAULT_SYNC_HOOKS));
}

#[test]
fn a_block_naming_no_root_belongs_to_the_top_level_project() {
    let top = temp_dir("installed-rootless");
    let app = top.join("packages/app");
    std::fs::create_dir_all(&app).unwrap();
    let hooks = top.join(".git/hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    let rootless = "#!/bin/sh\n# >>> ccting sync hook >>>\nccting sync\n# <<< ccting sync hook <<<\n";
    std::fs::write(hooks.join("post-commit"), rootless).unwrap();
    let vcs = repo_vcs(top.to_path_buf());
    assert!(sync_hook_installed_in(&vcs, &top, Some(hooks.clone()), &DEFAULT_SYNC_HOOKS));
    assert!(!sync_hook_installed_in(&vcs, &app, Some(hooks.clone()), &DEFAULT_SYNC_HOOKS));

    for codegraph in [
        format!("#!/bin/sh\n# >>> codegraph sync hook >>>\n# codegraph-root: {}\ncodegraph sync\n# <<< codegraph sync hook <<<\n", top.display()),
        "#!/bin/sh\n# >>> codegraph sync hook >>>\ncodegraph sync\n# <<< codegraph sync hook <<<\n".to_string(),
    ] {
        std::fs::write(hooks.join("post-commit"), codegraph).unwrap();
        assert!(!sync_hook_installed_in(&vcs, &top, Some(hooks.clone()), &DEFAULT_SYNC_HOOKS));
    }
}

#[test]
fn a_missing_hooks_directory_is_not_installed() {
    let root = temp_dir("installed-no-repo");
    assert!(!sync_hook_installed_in(&FakeVcs::default(), &root, None, &DEFAULT_SYNC_HOOKS));
}
