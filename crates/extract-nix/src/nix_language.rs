//! Nix registers no declaration types and no name, body or parameter fields: its hooks own every construct
//! (nix.ts:174-188).

use super::NixExtractor;
use ::extract_base::tree_sitter::LanguageExtractor;
use ::extract_base::tree_sitter::LanguageHooks;
use ::shared_model::Language;

impl LanguageExtractor for NixExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        tree_sitter_nix::LANGUAGE.into()
    }
    fn language(&self) -> Language {
        Language::Nix
    }
    fn name_field(&self) -> &'static str {
        ""
    }
    fn body_field(&self) -> &'static str {
        ""
    }
    fn params_field(&self) -> &'static str {
        ""
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
}
