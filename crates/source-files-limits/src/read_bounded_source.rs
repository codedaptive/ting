//! `read_bounded_source`: read a source file without ever holding more than the size limit plus one byte.

use std::io;
use std::path::Path;

use super::open_source::open_source;
use super::read_bounded_with::read_bounded_with;
use source_data::BoundedSource;

/// Follows the fork's `readBoundedSourceSync`, with the non-blocking open from its `readSourceText` on Unix.
/// `read_bounded_with` checks the path's metadata before opening, refusing non-regular files and returning
/// `bytes: None` for an oversize file without opening it. On Unix, `open_source` uses `O_NONBLOCK` to keep a FIFO
/// swapped in after that stat from blocking the open; the handle's fstat then refuses it. Regular-file reads are
/// unaffected by the flag; non-Unix uses an ordinary, potentially blocking open.
/// `read_bounded_with` checks the handle's size after opening and again after reading, and caps the read at one
/// byte past the limit because the file can grow between checks. An oversize result has `bytes: None`; after a
/// read, its recorded size is the larger of the bytes read and the final handle size.
///
/// Errors: the path's own I/O errors (`NotFound` for a missing file), and `InvalidInput` ("Source path is not a
/// regular file") for a directory or other non-file.
pub fn read_bounded_source(path: &Path) -> io::Result<BoundedSource> {
    read_bounded_with(path, open_source)
}
