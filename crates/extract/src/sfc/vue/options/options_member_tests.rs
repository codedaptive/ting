// codechi:test zut
use super::OptionsMember;

#[test]
fn compares_by_every_field() {
    let m = OptionsMember { name: "save".into(), start: 3, end: 9 };
    assert_eq!(m.clone(), m);
    assert_ne!(OptionsMember { end: 10, ..m.clone() }, m);
}
