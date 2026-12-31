// codechi:test zit
//! Attribute values: absent, not plain text, part plain text, and plain.

use super::test_support::with_first;
use super::CfmlExtractor;
use ::shared::Language;

/// What `tag_attr_value_node` gives for `name` on the first `kind` tag of `source`: `None` absent, `Some(None)` not
/// plain text, `Some(Some(text))` its text.
fn value(source: &str, kind: &str, name: &str, whole: bool) -> Option<Option<String>> {
    let extractor = CfmlExtractor::new("a.cfc", source, Language::Cfml, 0);
    with_first(source, kind, |tag| {
        extractor.tag_attr_value_node(tag, name, whole).map(|v| v.map(|n| source[n.byte_range()].to_string()))
    })
}

#[test]
fn zut_reads_direct_and_grouped_attributes_by_any_case() {
    let function = "<cffunction NAME=\"save\" access=private></cffunction>";
    assert_eq!(value(function, "cf_function_tag", "name", false), Some(Some("save".into())));
    assert_eq!(value(function, "cf_function_tag", "access", false), Some(Some("private".into())));
    let component = "<cfcomponent extends=\"Base\">\n</cfcomponent>";
    assert_eq!(value(component, "cf_component_open_tag", "EXTENDS", false), Some(Some("Base".into())));
}

#[test]
fn zut_tells_absent_from_hash_and_part_plain_values() {
    let tag = "<cfinclude template=\"#dir#/x.cfm\">";
    assert_eq!(value(tag, "cf_selfclose_tag", "missing", false), None);
    assert_eq!(value(tag, "cf_selfclose_tag", "template", true), Some(None));
    assert_eq!(value(tag, "cf_selfclose_tag", "template", false), Some(Some("/x.cfm".into())));
    assert_eq!(value("<cfinclude template=\"#v#\">", "cf_selfclose_tag", "template", true), Some(None));
    let bare = "<cfinclude template=bare.cfm>";
    assert_eq!(value(bare, "cf_selfclose_tag", "template", true), Some(Some("bare.cfm".into())));
}
