// codechi:test zit
use super::ProjectEnsureOutcome;

#[test]
fn default_has_no_index_or_lifecycle_metadata() {
    assert_eq!(
        ProjectEnsureOutcome::default(),
        ProjectEnsureOutcome::None { worktree: None, unbuilt: None }
    );
}
