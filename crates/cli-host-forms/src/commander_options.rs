//! `commander_options`: Commander 14's option scan for a command that takes no positionals, shared by the
//! `suspects` and `orphans` parsers and the `blast` refusal (the fork declares these commands through commander).

use super::commander_scan::commander_scan;

/// Reads `args` (the words after `command`) against `declarations` with `commander_scan` and returns each option
/// read, in order, as its declaration and its value (`None` for a switch). The scan's errors come back as they
/// are; then, unless the scan read a help option, any positional is the error, worded as Commander words it.
pub fn commander_options<'d>(
    declarations: &[&'d str],
    command: &str,
    args: &[String],
) -> Result<Vec<(&'d str, Option<String>)>, String> {
    let scan = commander_scan(declarations, args)?;
    if !scan.help && !scan.positionals.is_empty() {
        return Err(format!(
            "error: too many arguments for '{command}'. Expected 0 arguments but got {}.",
            scan.positionals.len()
        ));
    }
    Ok(scan.options)
}
