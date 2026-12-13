//! `is_shell_hook`: whether the sync block can be added to an existing hook.

/// Interpreters the block's shell snippet runs under.
const SHELL_INTERPRETERS: [&str; 7] = ["sh", "bash", "dash", "zsh", "ksh", "mksh", "ash"];

/// The fork's `isShellHook`: the shebang names a shell, directly or through `env` (skipping its options); a hook
/// with no shebang runs under `sh`.
pub(super) fn is_shell_hook(content: &str) -> bool {
    let first = content.split('\n').next().unwrap_or("").trim();
    let Some(command) = first.strip_prefix("#!") else {
        return true;
    };
    let words: Vec<&str> = command.split_whitespace().collect();
    let mut program = basename(words.first().copied().unwrap_or(""));
    if program == "env" {
        program = basename(words.iter().skip(1).find(|w| !w.starts_with('-')).copied().unwrap_or(""));
    }
    SHELL_INTERPRETERS.contains(&program)
}

fn basename(word: &str) -> &str {
    word.rsplit('/').next().unwrap_or(word)
}

/// The fork's `isEffectivelyEmpty`: every line is blank or a shebang, so the hook was only ever the sync block's.
pub(super) fn is_effectively_empty(content: &str) -> bool {
    content.split('\n').map(str::trim).all(|l| l.is_empty() || l.starts_with("#!"))
}
