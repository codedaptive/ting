// codechi:test zit
use super::push_rust_route::push_rust_route;
use crate::frameworks::FrameworkExtractionResult;
use ::shared::Language;

#[test]
fn zut_handler_columns_count_the_original_line_in_utf16_units() {
    let text = ".route(\"/x\",\n  /* emoji 🦀 */ get(api::show))";
    let start = text.find("api::show").unwrap();
    let mut found = FrameworkExtractionResult::default();
    push_rust_route(&mut found, "a.rs", text, 0, "get", "/x", start..start + 9, 0);
    let r = &found.references[0];
    assert_eq!(found.nodes[0].id, "route:a.rs:1:GET:/x");
    assert_eq!(found.nodes[0].end_column, 0);
    assert_eq!(found.nodes[0].language, Language::Rust);
    assert_eq!(r.reference_name, "show");
    assert_eq!(r.line, 2);
    assert_eq!(r.column, u32::try_from("  /* emoji 🦀 */ get(api::".encode_utf16().count()).unwrap());
}
