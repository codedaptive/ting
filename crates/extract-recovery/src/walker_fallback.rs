//! Supported kernel deferrals try the language's error-recovering walker; this path does not extract frameworks.

use extract_preparse_ccpp::{CExtractor, CppExtractor};
use extract_preparse_methods::append_cpp_macro_methods;
use extract_preparse_csharp::CsharpExtractor;
use extract_preparse_kotlin::KotlinExtractor;
use extract_preparse_text::pre_parse;
use extract_base::tree_sitter::LanguageExtractor;
use extract_base::{ExtractCancel, KernelError};
use shared::{ExtractionResult, Language};

/// A `Defer` in `err` runs the language's walker under the stack guard, stopped by `cancel`: a set token gives
/// `Cancelled`, and a stack overflow in the walk gives back the original `Defer`. Any other error, or a language
/// without a walker, returns `err` unchanged. An `Ok` carries `fallback_only: true` only when the walker read a tree
/// (`read_a_tree`); its no-tree answers (grammar not loaded, null tree, parse past its budget) leave it false.
pub fn walker_fallback(
    file_path: &str,
    content: &str,
    language: Language,
    err: KernelError,
    cancel: &ExtractCancel,
) -> Result<ExtractionResult, KernelError> {
    let walker: &dyn LanguageExtractor = match language {
        Language::C => &CExtractor,
        Language::Cpp => &CppExtractor,
        Language::Csharp => &CsharpExtractor,
        Language::Kotlin => &KotlinExtractor,
        _ => return extract_fallback::walker_fallback(file_path, content, language, err, cancel),
    };
    let mut result = extract_fallback::recover_with(file_path, content, walker, err, cancel)?;
    if language == Language::Cpp {
        append_cpp_macro_methods(
            &mut result,
            file_path,
            content,
            &pre_parse(file_path, content, Language::Cpp),
        );
    }
    Ok(result)
}
