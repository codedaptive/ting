// codechi:test zit
use super::symbol_id::SymbolId;

#[test]
fn zut_symbol_id_display() {
    // file, qualified name, expected string
    let cases: &[(&str, &str, &str)] = &[
        ("crates/a/src/v.rs", "Verdict", "crates/a/src/v.rs::Verdict"),
        ("a.rs", "Widget::work", "a.rs::Widget::work"),
    ];
    for &(file, qualified_name, expected) in cases {
        let id = SymbolId {
            file: file.into(),
            qualified_name: qualified_name.into(),
        };
        assert_eq!(id.to_string(), expected, "display {expected}");
        assert_eq!(
            SymbolId::parse(&id.to_string()),
            Some(id),
            "round trip {expected}"
        );
    }
}
