// codechi:test zit
//! Recorded tag expressions: their byte span, file row and UTF-16 column, and scope.

use super::test_support::with_first;
use super::{CfmlExtractor, TagExpression};
use ::shared::Language;

#[test]
fn zut_add_tag_expression_records_span_position_and_scope() {
    let source = "<p>\u{e9}</p>\n<p>\u{e9}</p><cfset b(1)>";
    let mut extractor = CfmlExtractor::new("p.cfm", source, Language::Cfml, 0);
    with_first(source, "call_expression", |call| extractor.add_tag_expression(call, "scope"));
    let start = source.find("b(1)").unwrap();
    let expected = TagExpression { start_byte: start, end_byte: start + 4, row: 1, column: 15, text_column: 0, scope_id: "scope".into() };
    assert_eq!(extractor.tag_expressions, [expected]);
}
