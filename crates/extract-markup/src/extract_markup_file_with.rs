//! `extract_markup_file_with`: markup/file-level routes, CFML and grammar-driven ArkTS, COBOL, Erlang, Nix, Objective-C,
//! Pascal, Solidity, Terraform, VB.NET and CFQuery extraction beside the kernel, stopped by a cancel token.

use extract_liquid::extract_liquid;
use extract_mybatis::extract_mybatis;
use extract_astro::extract_astro;
use extract_razor::extract_razor;
use extract_svelte::extract_svelte;
use extract_vue::extract_vue;
use extract_walkers::non_kernel_walker_extractor;
use ::extract_base::tree_sitter::extract_tree_sitter_timed;
use extract_base_context::ExtractCancel;
use extract_base::KernelError;
use shared_model::FILE_LEVEL_LANGUAGES;
use ::shared_model::{ExtractionResult, Language};

/// Extract `content` (the text of `file_path`) as `language` the way the fork's `extractFromSource`
/// (`src/extraction/tree-sitter.ts`) does for the `TS_SIDE_LANGUAGES` it routes to a hand-written extractor:
/// Svelte, Vue and Astro components (a file node holding the component, the script blocks through the kernel's
/// TypeScript, TSX or JavaScript walker, the calls and component tags in the markup, and a Vue component's Options
/// API methods); Razor views and Blazor components (a component node, the types its directives, tags and C#
/// blocks name, the C# through the kernel, and the references its executable inline `<script>` blocks make, with
/// the Razor in them blanked, in the block's JavaScript or TypeScript); Liquid templates (the snippets and
/// sections they render, their schema blocks and variables) and Shopify JSON templates (a `.json` path: the sections they list); XML through the
/// MyBatis extractor (a file node, and for a mapper file its statements, includes and `contains` edges); yaml, twig
/// and properties (`FILE_LEVEL_LANGUAGES`) as an empty result with `duration_ms` 0, as the fork's file-level branch
/// returns. ArkTS, COBOL, Erlang, Nix, Objective-C, Pascal, Solidity, Terraform, VB.NET and CFQuery use the native grammar-driven walker with their language
/// hooks, except a Delphi form (a `.dfm` or `.fmx` extension in any case, `is_form_path`), which goes through the
/// form extractor (`extract_dfm`: its components, their nesting and event handlers). CFML and CFScript go through
/// the CFML extractor (`extract_cfml`). This sits beside `extract_file`,
/// which keeps the kernel's languages. The fork's framework extractors that run after either route are not applied here.
///
/// Only the grammar-walker arms (ArkTS, COBOL, Erlang, Nix, Objective-C, Pascal, Solidity, Terraform, VB.NET and CFQuery) honour
/// `cancel`: once it is set that walk returns `KernelError::Cancelled`. The Delphi form route and the CFML route do not
/// check it.
///
/// Errors: any other language, the kernel's included, is `KernelError::NotMarkup`.
pub fn extract_markup_file_with(
    file_path: &str,
    content: &str,
    language: Language,
    cancel: &ExtractCancel,
) -> Result<ExtractionResult, KernelError> {
    match language {
        Language::Svelte => Ok(extract_svelte(file_path, content)),
        Language::Vue => Ok(extract_vue(file_path, content)),
        Language::Astro => Ok(extract_astro(file_path, content)),
        Language::Razor => Ok(extract_razor(file_path, content)),
        Language::Liquid => Ok(extract_liquid(file_path, content)),
        Language::Xml => Ok(extract_mybatis(file_path, content)),
        Language::Pascal if ::extract_pascal::dfm::is_form_path(file_path) => {
            Ok(::extract_pascal::dfm::extract_dfm(file_path, content))
        }
        Language::Cfml | Language::Cfscript => {
            Ok(::extract_cfml::cfml::extract_cfml(file_path, content, language))
        }
        _ => match non_kernel_walker_extractor(language, file_path, content) {
            Some(extractor) => {
                extract_tree_sitter_timed(file_path, content, extractor.as_ref(), cancel)
            }
            None if FILE_LEVEL_LANGUAGES.contains(&language) => Ok(ExtractionResult::default()),
            None => Err(KernelError::NotMarkup(language)),
        },
    }
}
