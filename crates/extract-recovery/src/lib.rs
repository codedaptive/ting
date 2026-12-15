//! Recover a deferred kernel parse with the matching language walker.

use ::extract_base::dart::DartExtractor;
use ::extract_base::javascript::JavaScriptExtractor;
use ::extract_base::lua::LuaExtractor;
use ::extract_base::luau::LuauExtractor;
use ::extract_base::python::PythonExtractor;
use ::extract_base::swift::SwiftExtractor;
use extract_base::tree_sitter::{extract_tree_sitter_timed, read_a_tree};
use extract_base_context::LanguageExtractor;
use ::extract_base::typescript::TypeScriptExtractor;
use extract_base_context::ExtractCancel;
use extract_base::KernelError;
use extract_preparse_ccpp::{CExtractor, CppExtractor};
use extract_preparse_csharp::CsharpExtractor;
use extract_preparse_kotlin::KotlinExtractor;
use extract_base::cpp_methods::append_cpp_macro_methods;
use extract_base::preprocess;
use ::shared_model::{ExtractionResult, Language};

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
    let walked = ::kernel::stack::run_guarded(|| {
        Ok(extract_tree_sitter_timed(file_path, content, extractor.as_ref(), cancel))
    })
    .map_err(|_| err)?;
    let mut result = walked?;
    result.fallback_only = read_a_tree(&result);
    if language == Language::Cpp {
        append_cpp_macro_methods(&mut result, file_path, content, &preprocess::cpp(content, file_path));
    }
    Ok(result)
}

fn walker_extractor(language: Language) -> Option<Box<dyn LanguageExtractor>> {
    match language {
        Language::C => Some(Box::new(CExtractor)),
        Language::Cpp => Some(Box::new(CppExtractor)),
        Language::Csharp => Some(Box::new(CsharpExtractor)),
        Language::Kotlin => Some(Box::new(KotlinExtractor)),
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
