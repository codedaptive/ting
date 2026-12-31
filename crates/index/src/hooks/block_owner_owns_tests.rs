// codechi:test rit
use super::block_owner::BlockOwner;
use super::hooks_test_support::repo_vcs;
use ::repo_state::git::temp_dir;

#[test]
fn owns_its_root_and_a_rootless_block_only_at_the_top_level() {
    let top = temp_dir("owner");
    let app = top.join("app");
    std::fs::create_dir_all(&app).unwrap();
    let git = repo_vcs(top.to_path_buf());
    let top_owner = BlockOwner::new(&git, &top);
    assert!(top_owner.owns(Some(&top.display().to_string())));
    assert!(!top_owner.owns(Some(&app.display().to_string())));
    assert!(top_owner.owns(None));
    assert!(top_owner.owns(None));
    assert_eq!(git.calls.borrow().len(), 1, "the toplevel is asked once");
    assert!(!BlockOwner::new(&git, &app).owns(None));
}
