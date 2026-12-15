//! `parse_input`: the grammar, text and encoding the indexer parses a file with.

use super::UnsupportedReason;
use extract_walkers::non_kernel_walker_extractor;
use extract_base_positions::ParseEncoding;
use extract_base_records::KERNEL_LANGUAGES;
use ::shared_model::Language;
use std::borrow::Cow;

/// The grammar, the text and the encoding the indexer parses `content` (the text of `path`) with as `language`,
/// routed as `extract_language_source_with` and `extract_markup_file_with` route it: a kernel language takes its
/// kernel grammar and `pre_parse`'s text in UTF-8; a grammar-walker language takes its extractor's grammar and
/// pre-parse hook in UTF-16, the walker's input. `Err(SeveralTrees)` for a file the indexer reads through a route
/// of its own, `Err(NotParsed)` for a language it parses no tree for.
pub(crate) fn parse_input<'a>(
    path: &str,
    content: &'a str,
    language: Language,
) -> Result<(::tree_sitter::Language, Cow<'a, str>, ParseEncoding), UnsupportedReason> {
    if KERNEL_LANGUAGES.contains(&language) {
        let grammar = ::kernel::langs::grammar_for(language.as_str()).ok_or(UnsupportedReason::NotParsed)?;
        let text = extract_base::preprocess::pre_parse(path, content, language);
        return Ok((grammar, text, ParseEncoding::Utf8));
    }
    if let Some(extractor) = non_kernel_walker_extractor(language, path, content) {
        return Ok((extractor.grammar(), extractor.hooks().pre_parse(content, path), ParseEncoding::Utf16));
    }
    // Pascal, CFML and CFScript reach here only as a Delphi form, tag-based CFML or tag-based CFScript:
    // `non_kernel_walker_extractor` took the rest.
    match language {
        Language::Svelte
        | Language::Vue
        | Language::Astro
        | Language::Razor
        | Language::Liquid
        | Language::Xml
        | Language::Pascal
        | Language::Cfml
        | Language::Cfscript => Err(UnsupportedReason::SeveralTrees),
        _ => Err(UnsupportedReason::NotParsed),
    }
}
