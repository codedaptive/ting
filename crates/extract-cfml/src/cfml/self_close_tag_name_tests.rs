// codechi:test zit
//! Void tag names read from the text after `<cf`.

use super::test_support::with_first;
use super::CfmlExtractor;
use ::shared::Language;

fn name(source: &str) -> Option<String> {
    let extractor = CfmlExtractor::new("a.cfm", source, Language::Cfml, 0);
    with_first(source, "cf_selfclose_tag", |tag| extractor.self_close_tag_name(tag))
}

#[test]
fn zut_self_close_tag_name_reads_the_name_after_cf_in_any_case() {
    assert_eq!(name("<cfinclude template=\"a.cfm\">").as_deref(), Some("include"));
    assert_eq!(name("<CFINCLUDE TEMPLATE=\"Upper.cfm\">").as_deref(), Some("include"));
    assert_eq!(name("<cfLog text=\"x\">").as_deref(), Some("log"));
}
