//! `max_dir_watches`: the cap on folder watches.

/// Each watched folder is one inotify watch on Linux, and the kernel's `fs.inotify.max_user_watches` (commonly 8k to
/// 128k) is shared by every process of the user: past this the watcher stops adding watches and warns once, since a
/// partly watched tree (with `<program> sync` as the backstop) beats breaking watching system-wide.
const DEFAULT_MAX_DIR_WATCHES: usize = 50_000;

/// The fork's `maxDirWatches` over `CCTING_MAX_DIR_WATCHES`: a positive whole number, else the default.
pub fn max_dir_watches(raw: Option<&str>) -> usize {
    raw.filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|s| s.parse::<usize>().ok())
        .filter(|&n| n > 0)
        .unwrap_or(DEFAULT_MAX_DIR_WATCHES)
}
