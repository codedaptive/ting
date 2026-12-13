//! `non_kernel_walker_extractor`: the grammar-walker extractor for a language outside the kernel.

use ::extract_base::tree_sitter::LanguageExtractor;
use ::shared::Language;

/// The grammar-walker extractor for `language` (the text `content` of `path`), a language outside
/// the kernel; for bare-script CFML or CFScript, the cfscript extractor. `None` for a Delphi form
/// path (`is_form_path`), tag-based CFML or CFScript, and every other language. `parse_input` and
/// `extract_markup_file_with` share it.
pub fn non_kernel_walker_extractor(
    language: Language,
    path: &str,
    content: &str,
) -> Option<Box<dyn LanguageExtractor>> {
    let extractor: Box<dyn LanguageExtractor> = match language {
        Language::Arkts => Box::new(::extract_arkts::arkts::ArktsExtractor::default()),
        Language::Cobol => Box::new(extract_cobol::CobolExtractor),
        Language::Erlang => Box::new(::extract_erlang::erlang::ErlangExtractor::default()),
        Language::Nix => Box::new(::extract_nix::nix::NixExtractor::default()),
        Language::Pascal if !::extract_pascal::dfm::is_form_path(path) => {
            Box::new(::extract_pascal::pascal::PascalExtractor)
        }
        Language::Solidity => Box::new(::extract_solidity::solidity::SolidityExtractor::default()),
        Language::Terraform => {
            Box::new(::extract_terraform::terraform::TerraformExtractor::default())
        }
        Language::Vbnet => Box::new(extract_vbnet::VbnetExtractor),
        Language::Objc => Box::new(::extract_objc::objc::ObjcExtractor::default()),
        Language::Cfquery => Box::new(::extract_cfml::cfquery::CfqueryExtractor::default()),
        Language::Cfml | Language::Cfscript
            if ::extract_cfml::cfml::is_bare_script_cfml(content) =>
        {
            Box::new(::extract_cfml::cfscript::CfscriptExtractor)
        }
        _ => return None,
    };
    Some(extractor)
}
