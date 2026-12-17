// codechi:test zit
use super::symbol_id::SymbolId;

#[test]
fn zut_symbol_id_parse() {
    // id, expected (file, qualified name)
    let cases: &[(&str, Option<(&str, &str)>)] = &[
        (
            "crates/a/src/v.rs::Verdict",
            Some(("crates/a/src/v.rs", "Verdict")),
        ),
        ("a.rs::Widget::work", Some(("a.rs", "Widget::work"))),
        ("Verdict", None),
        ("::x", None),
        ("a.rs::", None),
    ];
    for &(id, expected) in cases {
        let expected = expected.map(|(file, qualified_name)| SymbolId {
            file: file.into(),
            qualified_name: qualified_name.into(),
        });
        assert_eq!(SymbolId::parse(id), expected, "{id}");
    }
}
