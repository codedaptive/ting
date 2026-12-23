use super::check_parse::check_parse;
use super::parse_input::parse_input;
use super::ParseCheckAnswer;
use ::shared::{FileSource, Language};
use std::collections::HashMap;
use std::path::Path;

pub fn parse_check_with(
    files: &dyn FileSource,
    path: &str,
    content: &str,
    overrides: Option<&HashMap<String, Language>>,
    root_dir: Option<&Path>,
) -> ParseCheckAnswer {
    let language = ::source_files::detect_language_with(files, path, Some(content), overrides, root_dir);
    match parse_input(path, content, language) {
        Ok((grammar, text, encoding)) => check_parse(grammar, &text, encoding),
        Err(reason) => ParseCheckAnswer::Unsupported(reason),
    }
}
