// codechi:test rit
use super::{
    build_explore_blast::build_explore_blast,
    explore_test_fixture::{gather, project},
};
#[test]
fn rit_a_leaf_has_no_invented_blast_radius() {
    let fixture = project();
    assert!(build_explore_blast(&fixture.open(), &gather(), None, &|_| true)
        .unwrap()
        .is_empty());
}
