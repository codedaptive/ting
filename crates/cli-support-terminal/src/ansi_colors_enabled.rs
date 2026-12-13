//! Process-wide ANSI colour selection.

/// Applies the fork's colour precedence (`src/ui/color.ts:20-37` at `4fdda779`):
/// `--no-color`, `--color`, nonempty NO_COLOR, nonempty FORCE_COLOR, a stdout TTY with
/// TERM other than `dumb`, then nonempty CI. FORCE_COLOR `0` or `false` disables colour.
pub fn ansi_colors_enabled(
    args: &[String],
    env: &dyn Fn(&str) -> Option<String>,
    stdout_is_tty: bool,
) -> bool {
    if args.iter().any(|arg| arg == "--no-color") {
        return false;
    }
    if args.iter().any(|arg| arg == "--color") {
        return true;
    }
    if env("NO_COLOR").is_some_and(|value| !value.is_empty()) {
        return false;
    }
    if let Some(value) = env("FORCE_COLOR").filter(|value| !value.is_empty()) {
        return value != "0" && value.to_lowercase() != "false";
    }
    if stdout_is_tty && env("TERM").as_deref() != Some("dumb") {
        return true;
    }
    env("CI").is_some_and(|value| !value.is_empty())
}
