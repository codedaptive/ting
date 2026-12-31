// codechi:test zit
use crate::discover::UniquePaths;

#[test]
fn keeps_first_seen_order_without_repeats() {
    let mut paths = UniquePaths::default();
    for path in ["b", "a", "b", "c"] {
        paths.insert(path.to_string());
    }
    assert_eq!(paths.order, ["b", "a", "c"]);
}
