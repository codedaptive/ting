// codechi:test zut
use super::CfnptrField;

#[test]
fn an_unnamed_field_has_an_empty_name() {
    let field = CfnptrField { name: String::new(), index: 2, ptr: false, ty: "int".into() };
    assert_eq!(field.clone(), field);
    assert!(field.name.is_empty());
}
