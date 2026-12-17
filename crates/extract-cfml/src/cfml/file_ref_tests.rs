// codechi:test rit
//! Tag-walk references carry the file's path and language and the tag's start.

use super::test_support::with_first;
use super::CfmlExtractor;
use ::shared::{EdgeKind, Language, ReferenceKind};

#[test]
fn zut_file_ref_is_positioned_at_the_syntax_with_path_and_language() {
    let source = "<cfif x>\n  <cfinclude template=\"a.cfm\">\n</cfif>\n";
    let extractor = CfmlExtractor::new("app/p.cfm", source, Language::Cfml, 0);
    let reference = with_first(source, "cf_selfclose_tag", |tag| {
        extractor.file_ref("scope-id", "a.cfm".into(), EdgeKind::Imports, tag)
    });
    assert_eq!((reference.from_node_id.as_str(), reference.reference_name.as_str()), ("scope-id", "a.cfm"));
    assert_eq!(reference.reference_kind, ReferenceKind::Edge(EdgeKind::Imports));
    assert_eq!((reference.line, reference.column), (2, 2));
    assert_eq!(reference.file_path.as_deref(), Some("app/p.cfm"));
    assert_eq!(reference.language, Some(Language::Cfml));
}
