use std::io;
use std::path::Path;

use super::read_bounded_source_with::bounded_source;
use super::{open_source, read_bounded_with, BoundedSource, MAX_SOURCE_FILE_SIZE_BYTES};

pub fn read_bounded_source(path: &Path) -> io::Result<BoundedSource> {
    read_bounded_with(path, MAX_SOURCE_FILE_SIZE_BYTES, open_source).map(bounded_source)
}
