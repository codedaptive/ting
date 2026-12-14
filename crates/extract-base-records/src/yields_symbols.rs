//! `yields_symbols`: whether a language's files are expected to yield symbols.

use ::shared_model::Language;

use shared_model::FILE_LEVEL_LANGUAGES;

/// Whether files of this language are expected to yield symbols, so a file of such a language that yields none is
/// news. Not so for the file-level languages (`FILE_LEVEL_LANGUAGES`), nor xml (only MyBatis mappers and iBatis
/// sqlMaps yield symbols; other XML gets its file node alone), nor unknown. The fork's `yieldsSymbols`
/// (`src/extraction/grammars.ts`).
pub fn yields_symbols(language: Language) -> bool {
    !FILE_LEVEL_LANGUAGES.contains(&language) && !matches!(language, Language::Xml | Language::Unknown)
}
