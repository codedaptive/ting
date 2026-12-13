//! The watcher's degrade and warning texts, word for word from the fork (Tessera's output text matches it) except
//! that the command they name is `PROGRAM_NAME`'s. Functions, not constants: a `const &str` cannot be put together
//! from another constant without a macro crate.

use ::shared::PROGRAM_NAME;

/// Watch resources exhausted, at start or at run time.
pub(super) fn exhaustion_reason() -> String {
    format!(
        "OS watch/file limit exhausted; auto-sync disabled. Run `{PROGRAM_NAME} sync` (or install git sync hooks) to \
         refresh the graph after changes."
    )
}

/// The project folder itself went away while watched.
pub(super) fn root_gone_reason() -> String {
    format!(
        "The project folder was deleted or moved away while watched; auto-sync disabled. Run `{PROGRAM_NAME} sync` \
         once it is back to refresh the graph."
    )
}

/// Linux inotify watch budget spent: a warning, not a degrade, so it names the kernel knob to raise.
pub(super) fn inotify_limit_reason() -> String {
    format!(
        "Linux inotify watch limit reached (fs.inotify.max_user_watches); live watching now covers only part of the \
         project, so edits in unwatched directories will not auto-sync. Raise the limit (e.g. `sudo sysctl \
         fs.inotify.max_user_watches=1048576`, persisted in /etc/sysctl.d) and restart, or run `{PROGRAM_NAME} sync` \
         (or install git sync hooks) to refresh."
    )
}
