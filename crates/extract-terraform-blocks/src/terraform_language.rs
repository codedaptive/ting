//! The vendored HCL grammar with no declaration type lists: every Terraform construct is a `block` or an
//! `attribute`, told apart by its first identifier, so `visit_node` drives the whole extraction.

use super::TerraformExtractor;
use ::extract_base::tree_sitter::LanguageExtractor;
use ::extract_base::tree_sitter::LanguageHooks;
use ::shared::Language;

impl LanguageExtractor for TerraformExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        extract_terraform_expressions::terraform_grammar()
    }
    fn language(&self) -> Language {
        Language::Terraform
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
