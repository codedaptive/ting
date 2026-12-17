// codechi:test rit
//! One reference per listed supertype name.

use super::test_support::with_first;
use super::CfmlExtractor;
use ::shared::{EdgeKind, Language, ReferenceKind};

#[test]
fn zut_push_inheritance_refs_splits_trims_and_skips_empty_names() {
    let source = "\n  <cfcomponent implements=\"x\">\n</cfcomponent>";
    let mut extractor = CfmlExtractor::new("C.cfc", source, Language::Cfml, 0);
    with_first(source, "cf_component_open_tag", |tag| {
        extractor.push_inheritance_refs("cls", Some(" IFoo, ,IBar ".into()), EdgeKind::Implements, tag);
        extractor.push_inheritance_refs("cls", None, EdgeKind::Extends, tag);
        extractor.push_inheritance_refs("cls", Some(String::new()), EdgeKind::Extends, tag);
    });
    let got: Vec<(&str, u32, u32)> = extractor
        .result
        .unresolved_references
        .iter()
        .map(|r| (r.reference_name.as_str(), r.line, r.column))
        .collect();
    assert_eq!(got, [("IFoo", 2, 2), ("IBar", 2, 2)]);
    let kinds = extractor.result.unresolved_references.iter().all(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Implements));
    assert!(kinds);
}
