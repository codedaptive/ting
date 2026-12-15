//! `extract_markup_file`: markup/file-level routes, CFML and grammar-driven ArkTS, COBOL, Erlang, Nix, Objective-C, Pascal,
//! Solidity, Terraform, VB.NET and CFQuery extraction beside the kernel.

use super::extract_markup_file_with::extract_markup_file_with;
use extract_base_context::ExtractCancel;
use extract_base::KernelError;
use ::shared_model::ExtractionResult;
use ::shared_model::Language;

/// Extract `content` (the text of `file_path`) as `language` through the markup and file-level routes: Svelte, Vue and
/// Astro components, Razor views and Blazor components, Liquid templates and Shopify JSON templates, and XML through
/// the MyBatis extractor; yaml, twig and properties (`FILE_LEVEL_LANGUAGES`) as an empty result; ArkTS, COBOL, Erlang, Nix,
/// Objective-C, Pascal, Solidity, Terraform, VB.NET and CFQuery through the native grammar-driven walker, except a Pascal
/// form file (`.dfm` or `.fmx`), which goes through `extract_dfm`; CFML and CFScript through `extract_cfml`. The token is
/// one no caller sets; `extract_language_source_with` is the entry that takes an
/// `ExtractCancel`. A language hook in a walker language's walk can still set it (through `ctx.cancel`), which gives
/// `Err(KernelError::Cancelled)`.
///
/// Errors: any other language, the kernel's included, is `KernelError::NotMarkup`.
pub fn extract_markup_file(file_path: &str, content: &str, language: Language) -> Result<ExtractionResult, KernelError> {
    extract_markup_file_with(file_path, content, language, &ExtractCancel::new())
}
