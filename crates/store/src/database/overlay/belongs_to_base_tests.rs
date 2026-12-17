// codechi:test zut
use super::belongs_to_base::belongs_to_base;

#[test]
fn ids_below_the_layer_depth_belong_to_the_base() {
    assert!(belongs_to_base(1, 1));
    assert!(belongs_to_base(1, 1_099_511_627_775));
    assert!(!belongs_to_base(1, 1_099_511_627_776));
    assert!(!belongs_to_base(1, 1_099_511_627_781));
    assert!(belongs_to_base(2, 1_099_511_627_781));
    assert!(!belongs_to_base(2, 2_199_023_255_559));
}
