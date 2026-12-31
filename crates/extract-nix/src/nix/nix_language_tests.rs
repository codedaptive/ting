// codechi:test zit
use super::NixExtractor;
use ::extract_base::tree_sitter::LanguageExtractor;
use ::shared::Language;

/// nix.ts:174-188: no declaration types, and empty name, body and parameter fields.
#[test]
fn nix_registers_no_types_and_empty_fields() {
    let nix = NixExtractor;
    assert_eq!(nix.language(), Language::Nix);
    assert!(nix.function_types().is_empty());
    assert!(nix.variable_types().is_empty());
    assert!(nix.import_types().is_empty());
    assert!(nix.call_types().is_empty());
    assert_eq!((nix.name_field(), nix.body_field(), nix.params_field()), ("", "", ""));
}
