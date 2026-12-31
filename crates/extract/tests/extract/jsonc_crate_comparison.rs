// codechi:test zut
//! The `jsonc-parser` crate (0.34, every loose option off but comments and trailing commas) beside our reading of
//! Shopify JSON templates (`extract_markup_file`, which reads them as the fork's npm `jsonc-parser` 3.3.1 does), on
//! the fork's cases (`__tests__/extraction.test.ts` at f2b04c92) and on the four inputs where the two readers differ.
//! The crate answers the same on every fork case; it differs where it accepts what the npm reader rejects (a raw
//! control character in a string, whitespace other than space, tab, CR and LF) or rejects what it accepts (a lone
//! surrogate escape, nesting deeper than 512). Those differences change which sections a template links, which is
//! why the extractor does not use the crate.

use jsonc_parser::ast::Value;
use jsonc_parser::{parse_to_ast, CollectOptions, ParseOptions};
use ::extract::extract_markup_file;
use ::shared::Language;

/// The crate held to the fork's options: `parseTree(text, errors, { allowTrailingComma: true })`.
fn npm_like_options() -> ParseOptions {
    ParseOptions {
        allow_comments: true,
        allow_trailing_commas: true,
        allow_loose_object_property_names: false,
        allow_missing_commas: false,
        allow_single_quoted_strings: false,
        allow_hexadecimal_numbers: false,
        allow_unary_plus_numbers: false,
        allow_bare_decimal_point_numbers: false,
        allow_non_finite_numbers: false,
        allow_extended_string_escapes: false,
    }
}

/// The references the fork's `extractShopifyJsonSections` logic gives, with the text read by the crate: (name,
/// line, UTF-16 column); empty on any parse error.
fn crate_refs(text: &str) -> Vec<(String, u32, u32)> {
    let Ok(parsed) = parse_to_ast(text, &CollectOptions::default(), &npm_like_options()) else { return Vec::new() };
    let Some(Value::Object(root)) = parsed.value else { return Vec::new() };
    let Some(Value::Object(sections)) = root.get("sections").map(|p| &p.value) else { return Vec::new() };
    let mut seen = Vec::new();
    let mut out = Vec::new();
    for prop in &sections.properties {
        let Value::Object(section) = &prop.value else { continue };
        let Some(Value::StringLit(found)) = section.get("type").map(|p| &p.value) else { continue };
        if seen.contains(&found.value) {
            continue;
        }
        seen.push(found.value.clone());
        let before = &text[..found.range.start];
        let line_start = before.rfind('\n').map_or(0, |at| at + 1);
        let line = before.matches('\n').count() as u32 + 1;
        let column = text[line_start..found.range.start].encode_utf16().count() as u32;
        out.push((format!("sections/{}.liquid", found.value), line, column));
    }
    out
}

fn our_refs(text: &str) -> Vec<(String, u32, u32)> {
    let result = extract_markup_file("templates/product.json", text, Language::Liquid).expect("liquid");
    result.unresolved_references.into_iter().map(|r| (r.reference_name, r.line, r.column)).collect()
}

#[test]
fn the_crate_answers_the_fork_s_cases_as_the_npm_reader_does() {
    let notice = "/*\n * IMPORTANT: The contents of this file are auto-generated.\n */\n";
    for text in [
        "// a note\n{\"sections\": {\"main\": {\"type\": \"main-product\",}, \"hero\": {\"type\": \"hero\"},}, \"order\": [\"main\", \"hero\",],}".to_string(),
        format!("{notice}{{\n  \"sections\": {{\n    \"main\": {{ \"type\": \"main-product\", \"n\": \"/*x*/ // y\" }},\n    \"again\": {{ \"type\": \"main-product\" }}\n  }}\n}}"),
        "{\"\u{1F600}\": 1, \"sections\": {\"a\": {\"type\": \"caf\\u00e9\"}}}".to_string(),
        "{\"sections\": {\"main\": {\"type\": \"main-product\"}}".to_string(),
        "/* saved by the editor {\"sections\": {\"main\": {\"type\": \"main-product\"}}}".to_string(),
        "{\"sections\": {\"main\": {\"type\": \"main-product\"} \"hero\": {\"type\": \"hero\"}}}".to_string(),
        "{'sections': {\"a\": {\"type\": \"x\"}}}".to_string(),
        "{sections: {\"a\": {\"type\": \"x\"}}}".to_string(),
        "{\"sections\": {\"a\": {\"type\": \"x\", \"n\": 0x10}}}".to_string(),
        "{\"sections\": {\"a\": {\"type\": \"x\", \"n\": .5}}}".to_string(),
        "{\"sections\": {\"a\": {\"type\": \"x\\v\"}}}".to_string(),
        "{\"sections\": {\"a\": {\"type\": \"x\"}}} {}".to_string(),
        String::new(),
    ] {
        assert_eq!(crate_refs(&text), our_refs(&text), "{text:?}");
    }
}

#[test]
fn the_crate_differs_on_four_inputs() {
    // A lone surrogate escape: valid to the npm reader (a JavaScript string may hold one), an error to the crate.
    let lone = r#"{"sections": {"a": {"type": "x\udc00"}, "b": {"type": "y"}}}"#;
    assert_eq!(our_refs(lone).len(), 2);
    assert!(crate_refs(lone).is_empty());
    // Nesting deeper than 512 anywhere in the file: the crate stops at its maximum nesting depth.
    let deep = format!("{{\"sections\": {{\"a\": {{\"type\": \"deep\"}}}}, \"nest\": {}{}}}", "[".repeat(600), "]".repeat(600));
    assert_eq!(our_refs(&deep).len(), 1);
    assert!(crate_refs(&deep).is_empty());
    // A raw tab (any unit below U+0020) inside a string: an error to the npm reader, accepted by the crate.
    let tab = "{\"sections\": {\"a\": {\"type\": \"x\ty\"}}}";
    assert!(our_refs(tab).is_empty());
    assert_eq!(crate_refs(tab).len(), 1);
    // Whitespace other than space, tab, CR and LF (U+00A0, U+2028, a vertical tab): an unknown token to the npm
    // reader, whitespace to the crate.
    for space in ["\u{a0}", "\u{2028}", "\u{b}"] {
        let text = format!("{{\"sections\":{space}{{\"a\": {{\"type\": \"x\"}}}}}}");
        assert!(our_refs(&text).is_empty(), "{space:?}");
        assert_eq!(crate_refs(&text).len(), 1, "{space:?}");
    }
}
