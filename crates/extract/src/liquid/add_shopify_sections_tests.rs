// codechi:test rit
//! The fork's Shopify JSON template cases (`__tests__/extraction.test.ts` at f2b04c92, `describe('Liquid Shopify
//! JSON template section resolution')`): the references each file gives, where the fork's tests check the edges
//! they resolve to.

use super::extract_liquid;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

/// The notice Shopify's theme editor writes at the top of every JSON template and section group it saves.
const EDITOR_NOTICE: [&str; 5] = [
    "/*",
    " * ------------------------------------------------------------",
    " * IMPORTANT: The contents of this file are auto-generated.",
    " * ------------------------------------------------------------",
    " */",
];

fn refs(path: &str, text: &str) -> Vec<(String, u32, u32)> {
    let result = extract_liquid(path, text);
    assert_eq!(result.nodes.len(), 1, "a JSON template adds no nodes");
    assert!(result.unresolved_references.iter().all(|r| r.from_node_id == result.nodes[0].id
        && r.reference_kind == ReferenceKind::Edge(EdgeKind::References)
        && r.file_path.is_none()));
    result.unresolved_references.iter().map(|r| (r.reference_name.clone(), r.line, r.column)).collect()
}

fn names(path: &str, text: &str) -> Vec<String> {
    refs(path, text).into_iter().map(|r| r.0).collect()
}

fn want(items: &[(&str, u32, u32)]) -> Vec<(String, u32, u32)> {
    items.iter().map(|&(n, l, c)| (n.to_string(), l, c)).collect()
}

#[test]
fn a_template_links_each_section_type() {
    let product = r#"{"sections":{"main":{"type":"main-product"}},"order":["main"]}"#;
    assert_eq!(names("templates/product.json", product), ["sections/main-product.liquid"]);
    assert_eq!(names("templates/customers/login.json", &product.replace("main-product", "main-login")), ["sections/main-login.liquid"]);
}

#[test]
fn editor_saved_files_link_where_each_type_is_written() {
    for newline in ["\n", "\r\n"] {
        let mut group: Vec<&str> = EDITOR_NOTICE.to_vec();
        group.extend(["{", "  \"type\": \"header\",", "  \"name\": \"Header\",", "  \"sections\": {",
            "    \"bar\": { \"type\": \"announcement-bar\" },", "    \"header\": {", "      \"type\": \"header\"", "    }",
            "  },", "  \"order\": [\"bar\", \"header\"]", "}"]);
        let got = refs("sections/header-group.json", &group.join(newline));
        assert_eq!(got, want(&[("sections/announcement-bar.liquid", 10, 21), ("sections/header.liquid", 12, 14)]));
        let mut product: Vec<&str> = EDITOR_NOTICE.to_vec();
        product.extend(["{", "  \"sections\": {", "    \"main\": {", "      \"type\": \"main-product\",",
            "      \"settings\": { \"note\": \"https://example.com/*not-a-comment*/ // nor this\" }", "    },",
            "    \"again\": { \"type\": \"main-product\" }", "  },", "  \"order\": [\"main\", \"again\"]", "}"]);
        assert_eq!(refs("templates/product.json", &product.join(newline)), want(&[("sections/main-product.liquid", 9, 14)]));
    }
    let index = "{\n  \"sections\": {\n    \"main\": { \"type\": \"header\" }\n  },\n  \"order\": [\"main\"]\n}\n";
    assert_eq!(refs("templates/index.json", index), want(&[("sections/header.liquid", 3, 22)]));
}

#[test]
fn trailing_commas_are_read_as_shopify_accepts_them() {
    let text = "// a note\n{\"sections\": {\"main\": {\"type\": \"main-product\",}, \"hero\": {\"type\": \"hero\"},}, \"order\": [\"main\", \"hero\",],}";
    assert_eq!(names("templates/product.json", text), ["sections/main-product.liquid", "sections/hero.liquid"]);
}

#[test]
fn a_malformed_template_links_nothing() {
    for text in [
        r#"{"sections": {"main": {"type": "main-product"}}"#,
        r#"/* saved by the editor {"sections": {"main": {"type": "main-product"}}}"#,
        r#"{"sections": {"main": {"type": "main-product"} "hero": {"type": "hero"}}}"#,
    ] {
        assert!(refs("templates/product.json", text).is_empty(), "{text}");
    }
}

#[test]
fn only_a_string_type_in_an_object_section_of_a_root_sections_object_counts() {
    for text in [
        r#"[{"sections": {"main": {"type": "x"}}}]"#,
        r#"{"sections": [{"type": "x"}]}"#,
        r#"{"sections": {"main": "x", "b": {"type": 5}, "c": {"kind": "x"}}}"#,
        r#"{"other": {"sections": {"main": {"type": "x"}}}}"#,
    ] {
        assert!(refs("templates/product.json", text).is_empty(), "{text}");
    }
    // The first `sections` and the first `type` count, as findNodeAtLocation finds them.
    let text = r#"{"sections": {"a": {"type": "one", "type": "two"}}, "sections": {"b": {"type": "three"}}}"#;
    assert_eq!(names("templates/product.json", text), ["sections/one.liquid"]);
    let text = r#"{"sections": {"a": {"type": 1, "type": "two"}}}"#;
    assert!(names("templates/product.json", text).is_empty());
}

#[test]
fn columns_are_utf16_units_and_escapes_are_decoded() {
    let text = "{\"\u{1F600}\": 1, \"sections\": {\"a\": {\"type\": \"caf\\u00e9\"}}}";
    assert_eq!(refs("templates/product.json", text), want(&[("sections/caf\u{e9}.liquid", 1, 37)]));
}

#[test]
fn a_liquid_path_is_not_read_as_json() {
    let text = r#"{"sections": {"main": {"type": "main-product"}}}"#;
    assert!(extract_liquid("templates/product.liquid", text).unresolved_references.is_empty());
}
