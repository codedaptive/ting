use std::path::Path;

use ::shared::FileSource;

pub(crate) struct FrameworkView<'a> {
    pub(crate) files: &'a dyn FileSource,
    pub(crate) folder: &'a Path,
    pub(crate) is_left_out: &'a dyn Fn(&str) -> bool,
    pub(crate) head: Option<String>,
}
