// codechi:test zut
use super::CppMacro;

#[test]
fn compares_by_value() {
    let m = CppMacro { name: "M".into(), params: vec!["C".into()], body: vec![32], at: 4 };
    assert_eq!(m.clone(), m);
    assert_ne!(m, CppMacro { at: 5, ..m.clone() });
}
