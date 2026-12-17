// codechi:test rit
use super::block_owner::BlockOwner;
use super::hooks_test_support::repo_vcs;
use ::repo_state::git::temp_dir;

#[test]
fn keys_the_resolved_root_and_asks_git_nothing_yet() {
    let root = temp_dir("owner-new");
    let git = repo_vcs(root.to_path_buf());
    let spelled = root.join("sub/..");
    let owner = BlockOwner::new(&git, &spelled);
    assert_eq!(owner.root, root.display().to_string());
    assert!(owner.toplevel.get().is_none());
    assert!(git.calls.borrow().is_empty());
}
