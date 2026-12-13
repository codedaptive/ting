//! `parse_status_args`: the fork's `status [path]` options (`-j, --json`).

use super::status_args::StatusArgs;

/// Parses `status`'s arguments: `-j`/`--json` (short flags may be grouped, `-jj`), `--` ending the options, and at
/// most one positional (`-` is a positional). Errors are commander's messages; an unknown flag in a group is
/// reported by its single letter.
pub(crate) fn parse_status_args(args: &[String]) -> Result<StatusArgs, String> {
    let mut parsed = StatusArgs::default();
    let mut positional = Vec::new();
    let mut ended = false;
    for arg in args {
        if !ended && arg == "--" {
            ended = true;
        } else if ended || !arg.starts_with('-') || arg == "-" {
            positional.push(arg.clone());
        } else if arg.starts_with("--") {
            parse_flag(arg, &mut parsed)?;
        } else {
            for letter in arg[1..].chars() {
                parse_flag(&format!("-{letter}"), &mut parsed)?;
            }
        }
    }
    if positional.len() > 1 {
        return Err(format!(
            "error: too many arguments for 'status'. Expected 1 argument but got {}.",
            positional.len()
        ));
    }
    parsed.path = positional.pop();
    Ok(parsed)
}

fn parse_flag(flag: &str, parsed: &mut StatusArgs) -> Result<(), String> {
    match flag {
        "-j" | "--json" => parsed.json = true,
        _ => return Err(format!("error: unknown option '{flag}'")),
    }
    Ok(())
}
