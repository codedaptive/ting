//! `parse_check`: whether a file's text parses with the grammar the indexer would parse it with (SPEC-ting-xiu A3).

use super::check_parse::check_parse;
use super::parse_input::parse_input;
use super::ParseCheckAnswer;
use ::shared_model::Language;
use std::collections::HashMap;
use std::path::Path;

/// Whether `content`, the text of `path`, parses (SPEC-ting-xiu A3). It detects the language as the indexer does
/// (`detect_language` with `overrides` and `root_dir`) and parses with the indexer's grammar, pre-parse pass and
/// encoding; it writes nothing.
///
/// `Parses` is the tree-error check of the indexing grammar, so a file the index still recovers through its walker
/// fallback can answer `Errors`. `content` is the text the caller decoded (the tool decodes stdin with
/// `from_utf8_lossy`, as `indexed_text` does). This entry applies no size limit and no MPEG transport stream sniff:
/// `indexed_text` skips a `.ts` file whose raw bytes `is_mpeg_transport_stream` takes for video, but that sniff
/// needs the raw bytes, so the caller does it before calling, as it applies its own size limit; given only the
/// text, this entry parses such a file as TypeScript. A file the indexer reads through a route of its own, or whose
/// language it parses no tree for, is `Unsupported` with the reason; a grammar that does not load, or a parser that
/// gives no tree, is `NoTree`.
pub fn parse_check(
    path: &str,
    content: &str,
    overrides: Option<&HashMap<String, Language>>,
    root_dir: Option<(&Path, &dyn source_api::SourceLanguage)>,
) -> ParseCheckAnswer {
    let language = match root_dir {
        Some((root, source)) => source.detect_language(root, path, Some(content), overrides),
        None => source_model::detect_language(path, Some(content), overrides),
    };
    match parse_input(path, content, language) {
        Ok((grammar, text, encoding)) => check_parse(grammar, &text, encoding),
        Err(reason) => ParseCheckAnswer::Unsupported(reason),
    }
}
