// codechi:test zit
//! The synthesized expressions source keeps every expression on its file line.

use super::{CfmlExtractor, TagExpression};
use ::shared::Language;

/// Records the byte range of each `needle` in `source` (one occurrence each), in reverse order, as expressions.
fn extractor_with<'a>(source: &'a str, needles: &[&str]) -> CfmlExtractor<'a> {
    let mut extractor = CfmlExtractor::new("a.cfc", source, Language::Cfml, 0);
    for needle in needles.iter().rev() {
        let start = source.find(needle).unwrap();
        extractor.tag_expressions.push(TagExpression {
            start_byte: start,
            end_byte: start + needle.len(),
            row: 0,
            column: 0,
            text_column: 0,
            scope_id: (*needle).into(),
        });
    }
    extractor
}

#[test]
fn zut_expressions_are_sorted_joined_by_semicolons_on_their_own_lines() {
    let source = "<cfset b(1)><cfif c(2)>\n\n<cfreturn d(\n x)>";
    let mut extractor = extractor_with(source, &["b(1)", "c(2)", "d(\n x)"]);
    assert_eq!(extractor.tag_expression_source(), "b(1);c(2);\n\nd(\n x)");
    let columns: Vec<(&str, u32)> = extractor.tag_expressions.iter().map(|e| (e.scope_id.as_str(), e.text_column)).collect();
    assert_eq!(columns, [("b(1)", 0), ("c(2)", 5), ("d(\n x)", 0)]);
}

#[test]
fn zut_text_columns_count_utf16_units() {
    let source = "<cfset f(\"\u{1F600}\")><cfset g()>";
    let mut extractor = extractor_with(source, &["f(\"\u{1F600}\")", "g()"]);
    assert_eq!(extractor.tag_expression_source(), "f(\"\u{1F600}\");g()");
    // `f("😀")` is 7 UTF-16 units (the emoji is 2), then `;`.
    assert_eq!(extractor.tag_expressions[1].text_column, 8);
}
