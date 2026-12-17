// codechi:test zit
//! Attribute text: absent, empty for a hash value, and as written.

use super::test_support::with_first;
use super::CfmlExtractor;
use ::shared::Language;

#[test]
fn zut_tag_attr_is_absent_empty_or_the_written_text() {
    let source = "<cffunction name=\"Save\" returntype=\"#t#\"></cffunction>";
    let extractor = CfmlExtractor::new("a.cfc", source, Language::Cfml, 0);
    with_first(source, "cf_function_tag", |tag| {
        assert_eq!(extractor.tag_attr(tag, "name").as_deref(), Some("Save"));
        assert_eq!(extractor.tag_attr(tag, "returntype").as_deref(), Some(""));
        assert_eq!(extractor.tag_attr(tag, "access"), None);
    });
}
