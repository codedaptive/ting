// codechi:test zit
use super::*;

#[test]
fn options_default_to_unlimited_and_five_edges() {
    let options = SuspectOptions::default();
    assert_eq!(options.limit, None);
    assert_eq!(options.max_edges_per_target, 5);
}
