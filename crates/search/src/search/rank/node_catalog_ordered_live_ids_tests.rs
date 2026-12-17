// codechi:test zit
use super::rank_fixture::{catalog, node};

#[test]
fn offered_ids_come_back_once_each_in_live_row_order_without_unknown_ids() {
    let cat = catalog(&[
        node("a", "A", "f.rs"),
        node("b", "B", "f.rs"),
        node("c", "C", "f.rs"),
    ]);
    let offered = vec!["c".into(), "zz".into(), "a".into(), "c".into()];
    assert_eq!(cat.ordered_live_ids(offered), vec!["a", "c"]);
}

#[test]
fn nothing_offered_is_nothing_back() {
    let cat = catalog(&[node("a", "A", "f.rs")]);
    assert!(cat.ordered_live_ids(Vec::new()).is_empty());
}
