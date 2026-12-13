//! `classify_watch_error`: which kind of watch failure a `notify` error is.

use notify::ErrorKind;

use super::watch_error_kind::WatchErrorKind;

/// EMFILE and ENFILE (the same numbers on Linux and macOS); Windows' ERROR_TOO_MANY_OPEN_FILES. Raw numbers, since
/// `std::io::ErrorKind` has no variant for them.
#[cfg(unix)]
const EXHAUSTED_CODES: [i32; 2] = [24, 23];
#[cfg(windows)]
const EXHAUSTED_CODES: [i32; 1] = [4];
/// ENOSPC from `inotify_add_watch`: no watch descriptors left (not disk space).
const ENOSPC: i32 = 28;

/// The fork's `isWatchResourceExhaustion` and `isInotifyWatchExhaustion`. The structured code is preferred; the
/// message is matched only when there is none, as some failures arrive as bare text.
pub(super) fn classify_watch_error(error: &notify::Error) -> WatchErrorKind {
    match &error.kind {
        ErrorKind::MaxFilesWatch => WatchErrorKind::InotifyLimit,
        ErrorKind::Io(io) => match io.raw_os_error() {
            Some(code) if EXHAUSTED_CODES.contains(&code) => WatchErrorKind::Exhausted,
            Some(ENOSPC) if cfg!(target_os = "linux") => WatchErrorKind::InotifyLimit,
            None if names_exhaustion(&io.to_string()) => WatchErrorKind::Exhausted,
            _ => WatchErrorKind::Other,
        },
        ErrorKind::Generic(message) if names_exhaustion(message) => WatchErrorKind::Exhausted,
        _ => WatchErrorKind::Other,
    }
}

fn names_exhaustion(message: &str) -> bool {
    let lower = message.to_lowercase();
    lower.contains("emfile") || lower.contains("enfile") || lower.contains("too many open files")
}
