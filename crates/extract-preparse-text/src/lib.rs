//! Choose the source text to parse for a file's language.

use std::borrow::Cow;

use extract_base::preprocess;
use ::shared_model::Language;

/// The text the kernel parses for `source`: the language's `preParse` applied for C, C++, C# and Kotlin, and
/// `source` itself for every other language. The fork has hooks for TypeScript/TSX (`blankFlowSyntax`,
/// `blankExportTypeStar`) and Swift (`joinSwiftCompositionContinuations`) too; they are not ported here, so those
/// files reach the kernel as written. `file_path` rides along for C++'s passes gated on the extension
/// (`.metal` attributes, `.cu`/`.cuh` CUDA). Every hook works on the source's UTF-16 code units and keeps each offset
/// (one C pass the fork writes can shorten a `va_arg (…)` call, which this keeps too), so the kernel reads the
/// fork's text.
pub fn pre_parse<'a>(file_path: &str, source: &'a str, language: Language) -> Cow<'a, str> {
    match language {
        Language::C => preprocess::c(source),
        Language::Cpp => preprocess::cpp(source, file_path),
        Language::Csharp => preprocess::csharp(source),
        Language::Kotlin => preprocess::kotlin(source),
        _ => Cow::Borrowed(source),
    }
}
