// codechi:test zut
use super::base_chain;

#[test]
fn base_chain_prepends_each_revision() {
    for (revision, below, expected) in [
        (5, None, "5"),
        (7, Some("5"), "7/5"),
        (9, Some("7/5"), "9/7/5"),
    ] {
        assert_eq!(base_chain(revision, below), expected, "{revision} over {below:?}");
    }
}
