// codechi:test zut
// Fork fences.ts:37-37.
#[test]
fn rebuild_refusal_has_the_shared_message() {
    assert_eq!(crate::REBUILD_IN_PROGRESS_MESSAGE, "Another index rebuild is already in progress.");
}
