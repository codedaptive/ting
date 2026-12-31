// codechi:test zit
use super::PascalExtractor;
use ::extract_base::tree_sitter::LanguageExtractor;

#[test]
fn the_walker_reached_hook_blanks_a_parameter_attribute_keeping_offsets() {
    // pascal.ts:7-10: `const [ref] AValue` loses its attribute, offsets kept (#2545).
    let source = "procedure P(const [ref] AValue: Integer);";
    let parsed = PascalExtractor.hooks().pre_parse(source, "U.pas");
    assert_eq!(parsed, "procedure P(const       AValue: Integer);");
    assert_eq!(parsed.len(), source.len());
}

#[test]
fn source_without_delphi_only_syntax_is_unchanged() {
    let source = "unit U; interface implementation end.";
    assert_eq!(PascalExtractor.hooks().pre_parse(source, "U.pas"), source);
}
