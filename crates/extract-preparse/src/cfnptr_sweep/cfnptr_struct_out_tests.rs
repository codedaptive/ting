// codechi:test zit
use super::{CfnptrField, CfnptrStructOut};

#[test]
fn compares_by_value_fields_included() {
    let field = CfnptrField { name: "fn".into(), index: 0, ptr: true, ty: String::new() };
    let a = CfnptrStructOut { id: "struct:s".into(), parsed: true, fields: vec![field] };
    assert_eq!(a.clone(), a);
    assert_ne!(CfnptrStructOut { fields: vec![], ..a.clone() }, a);
}
