// codechi:test zit
//! Generic tag names, lowercased and without `cf`.

use super::test_support::with_first;
use super::CfmlExtractor;
use ::shared::Language;

#[test]
fn zut_cf_tag_name_is_lowercased_without_the_prefix() {
    for (source, expected) in [
        ("<cfLoop condition=\"x\"></cfLoop>", "loop"),
        ("<CFINTERFACE>\n</CFINTERFACE>", "interface"),
        ("<cfprocessingdirective suppresswhitespace=\"true\"></cfprocessingdirective>", "processingdirective"),
    ] {
        let extractor = CfmlExtractor::new("a.cfm", source, Language::Cfml, 0);
        let got = with_first(source, "cf_tag", |tag| extractor.cf_tag_name(tag));
        assert_eq!(got.as_deref(), Some(expected), "{source}");
    }
}
