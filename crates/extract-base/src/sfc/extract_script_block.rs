//! `extract_script_block`: one script block through the kernel, where the fork runs its `TreeSitterExtractor`.

use crate::kernel_parse::extract_file;
use ::shared_model::ExtractionError;
use ::shared_model::ExtractionResult;
use ::shared_model::Language;
use ::shared_model::Severity;

/// The extraction of `units` (a script block's text, UTF-16) as `language` at `file_path`, through `extract_file`,
/// so the block gets the kernel's walker and the TypeScript-side steps `extract_file` applies. The kernel returns
/// lines and columns relative to the block; `fold_script_result` moves them for Svelte, Vue and Astro, while Razor
/// adjusts reference lines itself and discards the other results. The kernel can decline a block (a parse error
/// defers it): this returns a warning naming the language and kernel message instead; Razor discards that warning.
pub fn extract_script_block(file_path: &str, units: &[u16], language: Language) -> ExtractionResult {
    let content = String::from_utf16_lossy(units);
    extract_file(file_path, &content, language).unwrap_or_else(|error| ExtractionResult {
        errors: vec![ExtractionError {
            message: format!("the kernel gave no result for a {language} script block: {error}"),
            file_path: Some(file_path.to_string()),
            line: None,
            column: None,
            severity: Severity::Warning,
            code: None,
        }],
        ..ExtractionResult::default()
    })
}
