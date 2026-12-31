// codechi:test zut
use super::RawMember;

#[test]
fn compares_by_every_field() {
    let m = RawMember { name: "data".into(), start: 1, value_at: 5, end: 20, shorthand: true };
    assert_eq!(m.clone(), m);
    assert_ne!(RawMember { shorthand: false, ..m.clone() }, m);
}
