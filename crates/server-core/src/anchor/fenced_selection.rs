use std::path::PathBuf;

#[derive(Debug, PartialEq)]
pub enum FencedSelection {
    Fenced(PathBuf),
    Selected(Option<PathBuf>),
}
