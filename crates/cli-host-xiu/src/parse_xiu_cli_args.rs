//! `parse_xiu_cli_args`: the argument parser the Xiu commands share, Commander 14's rules over their options.

use cli_host_forms::commander_scan;
use super::xiu_cli_args::XiuCliArgs;
use super::xiu_form::XiuForm;

/// The declarations every Xiu command takes; one ending in `>` takes a value.
const HELP: &str = "-h, --help";
const JSON: &str = "--json";
const PATH: &str = "-p, --path <path>";

/// Reads the arguments after `form.command` with `commander_scan` (its error first: a missing value, then an
/// unknown option unless a help option was read); a repeated `--path` keeps its last value. A help option read as
/// a switch returns the operands and options with `help` set, as Commander answers help before it counts
/// operands. Otherwise fewer operands than `form.operands` names is `error: missing required argument '<name>'`
/// for the first absent one, and more than it names for a command that is not variadic is Commander 14's
/// too-many-arguments line.
pub(crate) fn parse_xiu_cli_args(form: &XiuForm, args: &[String]) -> Result<XiuCliArgs, String> {
    let scan = commander_scan(&[PATH, JSON, HELP], args)?;
    let (count, expected) = (scan.positionals.len(), form.operands.len());
    if !scan.help {
        if let Some(absent) = form.operands.get(count) {
            return Err(format!("error: missing required argument '{absent}'"));
        }
        if count > expected && !form.variadic {
            let plural = if expected == 1 { "" } else { "s" };
            return Err(format!(
                "error: too many arguments for '{}'. Expected {expected} argument{plural} but got {count}.",
                form.command
            ));
        }
    }
    let mut parsed = XiuCliArgs { operands: scan.positionals, path: None, json: false, help: scan.help };
    for (declaration, value) in scan.options {
        match declaration {
            PATH => parsed.path = value,
            JSON => parsed.json = true,
            // `HELP`, the one declaration left: `parsed.help` already holds it.
            _ => {}
        }
    }
    Ok(parsed)
}
