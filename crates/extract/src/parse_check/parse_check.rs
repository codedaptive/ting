use super::{parse_check_with, ParseCheckAnswer};
use ::shared::Language;
use ::source_files::DiskFileSource;
use std::collections::HashMap;
use std::path::Path;

pub fn parse_check(
    path: &str,
    content: &str,
    overrides: Option<&HashMap<String, Language>>,
    root_dir: Option<&Path>,
) -> ParseCheckAnswer {
    parse_check_with(&DiskFileSource, path, content, overrides, root_dir)
}
