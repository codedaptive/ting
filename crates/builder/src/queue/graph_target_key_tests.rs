// codechi:test zut
use super::queue_test_support::graph_target;
use super::GraphKey;

#[test]
fn a_targets_key_is_its_repository_commit_parent_and_scope() {
    for (label, target, expected) in [
        ("root", graph_target("/w", "main", "c1", None), GraphKey {
            repository: "/repo/.git".into(), commit: "c1".into(), parent: None, scope_digest: "scope".into(),
        }),
        ("over a parent", graph_target("/other", "topic", "c2", Some("p")), GraphKey {
            repository: "/repo/.git".into(), commit: "c2".into(), parent: Some("p".into()), scope_digest: "scope".into(),
        }),
    ] {
        assert_eq!(target.key(), expected, "{label}");
    }
    assert_eq!(
        graph_target("/a", "main", "c1", None).key(),
        graph_target("/b", "topic", "c1", None).key(),
        "the folder and the branch are not part of the key"
    );
}
