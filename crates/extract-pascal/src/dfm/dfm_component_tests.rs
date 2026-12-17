// codechi:test rit
use super::dfm_component;
use ::shared::{Language, NodeKind};
use ::source_files::js::js_view;

#[test]
fn a_component_on_its_declaration_line() {
    // dfm-extractor.ts:113-129 for `  object Button1: TButton` on line 5 of `Form1.dfm`.
    let line = js_view(&"  object Button1: TButton".encode_utf16().collect::<Vec<u16>>());
    let node = dfm_component("src/Form1.dfm", &line, (9..16, 18..25), 5, 42);
    assert_eq!(node.kind, NodeKind::Component);
    assert_eq!(node.name, "Button1");
    assert_eq!(node.qualified_name, "src/Form1.dfm#Button1");
    assert_eq!(node.signature.as_deref(), Some("TButton"));
    assert_eq!(node.language, Language::Pascal);
    assert_eq!((node.start_line, node.end_line, node.start_column, node.end_column), (5, 5, 0, 25));
    assert_eq!(node.updated_at, 42);
    // generateNodeId: `component:` and the first 32 hex digits of sha256("src/Form1.dfm:component:Button1:5").
    assert_eq!(node.id, "component:511096054e810cad455cc6ee848c65fb");
}

#[test]
fn the_end_column_counts_utf16_units() {
    // U+1F600 is two UTF-16 units: the line is 14 units long.
    let line = js_view(&"object F: T \u{1f600}".encode_utf16().collect::<Vec<u16>>());
    assert_eq!(dfm_component("a.dfm", &line, (7..8, 10..11), 1, 0).end_column, 14);
}
