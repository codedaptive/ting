// codechi:test zut
use super::CfnptrStructIn;

#[test]
fn compares_by_value() {
    let a = CfnptrStructIn { id: "struct:s".into(), start_line: 3, end_line: 9 };
    assert_eq!(a.clone(), a);
    assert_ne!(CfnptrStructIn { end_line: 3, ..a.clone() }, a);
}
