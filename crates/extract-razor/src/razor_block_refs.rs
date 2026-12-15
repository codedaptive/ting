//! `razor_block_refs`: the fork's `RazorExtractor.processCodeBlocks`.

use extract_base::kernel_parse::extract_file;
use ::source_model::js::is_js_space;
use ::source_model::js::js_view;
use super::razor_code_blocks;
use ::shared_model::ExtractionError;
use ::shared_model::ExtractionResult;
use ::shared_model::Language;
use ::shared_model::Severity;

/// The references the C# in the Razor file's code blocks makes (`units` is its text), all the component's, in a
/// result holding nothing else but warnings. Each block that is not blank is wrapped in a class, as a Blazor
/// `@code` body compiles into the component's partial class (`class __RazorCode__ {\n<content>\n}`), and
/// extracted with the kernel's C# walker (`extract_file`, so the C# `preParse` blanking applies); its nodes and
/// edges are dropped and each reference is kept, moved to the component, to the component file's path and to
/// Razor, at the block's line in the file (the wrapper's first line takes one off; columns are kept as the wrapper
/// gives them). The kernel declines a block whose parse has errors (markup inside `@{ }`, a `RenderFragment`):
/// that block gives no references and a warning naming the kernel's message, where the fork's extractor recovers
/// and still gives the block's references.
pub(crate) fn razor_block_refs(file_path: &str, units: &[u16], component_id: &str) -> ExtractionResult {
    let mut out = ExtractionResult::default();
    for (content, line_offset) in razor_code_blocks(&js_view(units)) {
        let text = &units[content];
        if js_view(text).iter().all(|&b| is_js_space(b)) {
            continue;
        }
        let wrapped = format!("class __RazorCode__ {{\n{}\n}}", String::from_utf16_lossy(text));
        let result = match extract_file(file_path, &wrapped, Language::Csharp) {
            Ok(result) => result,
            Err(error) => {
                out.errors.push(ExtractionError {
                    message: format!("the kernel gave no result for a csharp code block: {error}"),
                    file_path: Some(file_path.to_string()),
                    line: Some(line_offset + 1),
                    column: None,
                    severity: Severity::Warning,
                    code: None,
                });
                continue;
            }
        };
        for mut reference in result.unresolved_references {
            reference.from_node_id = component_id.to_string();
            reference.line = (reference.line + line_offset).saturating_sub(1);
            reference.file_path = Some(file_path.to_string());
            reference.language = Some(Language::Razor);
            out.unresolved_references.push(reference);
        }
    }
    out
}
