//! `command_help_row`: one command's row of the program help.

use super::program_help::COMMANDS;
use shared::PROGRAM_NAME;

/// The program help's row for `command`: its term (such as `"symbol [options] <symbol>"`) and its description
/// with `{program}` replaced by `PROGRAM_NAME`. A row matches when one of the `|`-separated names in its term's
/// first word (`daemon|daemons`) is `command`; `None` when no row does.
pub fn command_help_row(command: &str) -> Option<(&'static str, String)> {
    COMMANDS
        .iter()
        .find(|(term, _)| term.split(' ').next().is_some_and(|names| names.split('|').any(|name| name == command)))
        .map(|(term, description)| (*term, description.replace("{program}", PROGRAM_NAME)))
}
