// codechi:test zut
use super::depth_label::depth_label;

#[test]
fn a_bounded_walk_names_its_depth() {
    assert_eq!(depth_label(Some(3)), "depth 3");
}

#[test]
fn an_unbounded_walk_is_the_full_closure() {
    assert_eq!(depth_label(None), "full closure");
}
