//! Walk deferred files with the base language extractors or a supplied language hook.

use ::extract_base::dart::DartExtractor;
use ::extract_base::javascript::JavaScriptExtractor;
use ::extract_base::lua::LuaExtractor;
use ::extract_base::luau::LuauExtractor;
use ::extract_base::python::PythonExtractor;
use ::extract_base::swift::SwiftExtractor;
use ::extract_base::tree_sitter::{extract_tree_sitter_timed, read_a_tree, LanguageExtractor};
use ::extract_base::typescript::TypeScriptExtractor;
use ::extract_base::{ExtractCancel, KernelError};
use ::shared::{ExtractionResult, Language};

/// This entry handles the walkers from `extract-base`.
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
    if !matches!(err, KernelError::Defer(_)) {
        return Err(err);
    }
    let Some(extractor) = walker_extractor(language) else {
        return Err(err);
    };
    recover_with(file_path, content, extractor.as_ref(), err, cancel)
}

/// Run the selected walker for a deferral. Cancellation propagates and a stack
/// overflow restores the original deferral. Only a real tree marks a fallback.
pub fn recover_with(
    file_path: &str,
    content: &str,
    extractor: &dyn LanguageExtractor,
    err: KernelError,
    cancel: &ExtractCancel,
) -> Result<ExtractionResult, KernelError> {
    if !matches!(err, KernelError::Defer(_)) {
        return Err(err);
    }
    let walked = ::kernel::stack::run_guarded(|| {
        Ok(extract_tree_sitter_timed(file_path, content, extractor, cancel))
    })
    .map_err(|_| err)?;
    let mut result = walked?;
    result.fallback_only = read_a_tree(&result);
    Ok(result)
}

fn walker_extractor(language: Language) -> Option<Box<dyn LanguageExtractor>> {
    match language {
        Language::Swift => Some(Box::new(SwiftExtractor)),
        Language::Rust => Some(Box::new(::extract_base::rust::RustExtractor)),
        Language::Typescript | Language::Tsx => Some(Box::new(TypeScriptExtractor { language })),
        Language::Javascript | Language::Jsx => Some(Box::new(JavaScriptExtractor { language })),
        Language::Dart => Some(Box::new(DartExtractor)),
        Language::Lua => Some(Box::new(LuaExtractor)),
        Language::Luau => Some(Box::new(LuauExtractor)),
        Language::Python => Some(Box::new(PythonExtractor)),
        _ => None,
    }
}
