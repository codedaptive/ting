// codechi:test zit
//! A generic tag's start tag, and none for a tag without one.

use super::test_support::with_first;
use super::CfmlExtractor;
use ::shared::Language;

#[test]
fn zut_cf_start_tag_finds_the_start_tag_of_a_generic_tag() {
    let source = "<cfloop condition=\"x\"></cfloop>";
    let extractor = CfmlExtractor::new("a.cfm", source, Language::Cfml, 0);
    let got = with_first(source, "cf_tag", |tag| extractor.cf_start_tag(tag).map(|s| (s.kind(), s.start_byte(), s.end_byte())));
    assert_eq!(got, Some(("cf_start_tag", 0, 22)));
    let none = with_first("<cfinclude template=\"a\">", "cf_selfclose_tag", |tag| extractor.cf_start_tag(tag).is_none());
    assert!(none);
}
