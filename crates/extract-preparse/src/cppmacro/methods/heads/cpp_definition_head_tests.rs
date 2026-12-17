// codechi:test zut
use super::CppDefinitionHead;

#[test]
fn compares_by_value() {
    let head = CppDefinitionHead { receiver: "C".into(), name: "f".into(), return_text: vec![105], head: "i C::f()".into() };
    assert_eq!(head.clone(), head);
    assert_ne!(head, CppDefinitionHead { name: "g".into(), ..head.clone() });
}
