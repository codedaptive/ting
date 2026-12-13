//! `pre_parse`: the fork's `preParsedSource` (`src/extraction/kernel/index.ts`).

use std::borrow::Cow;

use extract_preparse_c::pre_parse_c;
use extract_preparse_cpp::pre_parse_cpp;
use super::csharp::blank_csharp_directives;
use super::kotlin::pre_parse_kotlin;
use ::shared::Language;

/// The text the kernel parses for `source`: the language's `preParse` applied for C, C++, C# and Kotlin, and
/// `source` itself for every other language. The fork has hooks for TypeScript/TSX (`blankFlowSyntax`,
/// `blankExportTypeStar`) and Swift (`joinSwiftCompositionContinuations`) too; they are not ported here, so those
/// files reach the kernel as written. `file_path` rides along for C++'s passes gated on the extension
/// (`.metal` attributes, `.cu`/`.cuh` CUDA). Every hook works on the source's UTF-16 code units and keeps each offset
/// (one C pass the fork writes can shorten a `va_arg (…)` call, which this keeps too), so the kernel reads the
/// fork's text.
pub fn pre_parse<'a>(file_path: &str, source: &'a str, language: Language) -> Cow<'a, str> {
    let units: Vec<u16> = match language {
        Language::C | Language::Cpp | Language::Csharp | Language::Kotlin => source.encode_utf16().collect(),
        _ => return Cow::Borrowed(source),
    };
    let out = match language {
        Language::C => pre_parse_c(&units),
        Language::Cpp => pre_parse_cpp(&units, file_path),
        Language::Kotlin => pre_parse_kotlin(&units),
        _ => blank_csharp_directives(&units),
    };
    if out == units {
        Cow::Borrowed(source)
    } else {
        Cow::Owned(String::from_utf16_lossy(&out))
    }
}
