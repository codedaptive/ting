// codechi:test rit
//! Access modifiers and parameter signatures of cfscript functions.

use super::test_support::with_first;
use super::CfscriptExtractor;
use ::extract_base::tree_sitter::MetadataHooks;
use ::shared::Visibility;
use ::extract_base::tree_sitter::WalkSource;

fn visibility(source: &str) -> Option<Visibility> {
    with_first(source, "function_declaration", |n, s| CfscriptExtractor.visibility_in(n, &WalkSource::utf8(s)))
}

#[test]
fn zut_visibility_maps_each_cfml_access_modifier() {
    assert_eq!(visibility("public string function f() {}"), Some(Visibility::Public));
    assert_eq!(visibility("private void function g() {}"), Some(Visibility::Private));
    assert_eq!(visibility("package function h() {}"), Some(Visibility::Internal));
    assert_eq!(visibility("remote function i() {}"), Some(Visibility::Public));
    assert_eq!(visibility("function j() {}"), None);
}

#[test]
fn zut_signature_is_the_parameter_list_as_written() {
    let got = with_first("function f(required string a, b=1) {}", "function_declaration", |n, s| {
        CfscriptExtractor.signature(n, &WalkSource::utf8(s))
    });
    assert_eq!(got.as_deref(), Some("(required string a, b=1)"));
}
