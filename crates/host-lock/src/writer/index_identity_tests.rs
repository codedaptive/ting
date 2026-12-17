// codechi:test zut
use super::IndexIdentity;

#[test]
fn compares_by_value() {
    let a = IndexIdentity {
        dir_id: "1:2".into(),
        db_id: "1:3".into(),
        db_links: 1,
    };
    assert_eq!(a, a.clone());
}
