//! `open_source`: Unix opens are non-blocking so a FIFO swapped in after the pre-stat cannot stall the open.

use std::fs::File;
#[cfg(unix)]
use std::fs::OpenOptions;
use std::io;
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

/// Opens read-only with `O_NONBLOCK` so a FIFO substituted after the path check cannot block the open.
#[cfg(unix)]
pub(super) fn open_source(path: &Path) -> io::Result<File> {
    OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK).open(path)
}

/// Opens read-only using the platform's ordinary, potentially blocking open.
#[cfg(not(unix))]
pub(super) fn open_source(path: &Path) -> io::Result<File> {
    File::open(path)
}
