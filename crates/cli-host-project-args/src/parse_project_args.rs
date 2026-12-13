//! `parse_project_args`: the `project` command line, parsed as Commander 14 parses the fork's registration (fork
//! `src/extensions/host/extension.ts:35-72` at `4fdda779`), with `register` added (spec rule 11).

use super::project_args::ProjectArgs;
use super::project_help::project_help;
use ::builder::registry::ProjectKind;

const SUBCOMMANDS: [&str; 6] = ["list", "seed", "register", "pin", "unpin", "remove"];

/// What one pass of Commander's `parseOptions` leaves: the operands, the first unknown option with every token after
/// it, whether `-j`/`--json` was consumed, the last `--base` and `--kind` values, and the first value-option error.
struct Pass {
    operands: Vec<String>,
    unknown: Vec<String>,
    json: bool,
    base: Option<String>,
    kind: ProjectKind,
    value_error: Option<String>,
}

/// The arguments after `project`, read in two passes as Commander reads them: the project's own (it declares no
/// option, so the first `-`token sends it and the rest to the unknown list), then the chosen subcommand's on that
/// unknown list. `help [command]`, `-h` and `--help` give help; a bare `project` fails with the project's help, as
/// Commander prints it on stderr with exit 1. A leaf checks, in this order: help, the first missing or invalid
/// option value, an unknown option, a missing operand, too many operands, and for `register` a missing `--base`. An
/// `--` at the project level is dropped and ends option parsing.
pub fn parse_project_args(args: &[String]) -> ProjectArgs {
    let top = parse_options(args, None);
    let first = top.operands.first().map(String::as_str);
    match first {
        Some(leaf) if SUBCOMMANDS.contains(&leaf) => return parse_leaf(leaf, &top.operands[1..], &top.unknown),
        Some("help") => return help_command(top.operands.get(1).map(String::as_str)),
        _ => {}
    }
    if top.unknown.iter().any(|arg| is_help(arg)) {
        return ProjectArgs::Help(project_help(None));
    }
    match (first, top.unknown.first()) {
        (Some(name), _) => ProjectArgs::Fail(format!("error: unknown command '{name}'\n")),
        (None, Some(option)) => ProjectArgs::Fail(format!("error: unknown option '{option}'\n")),
        (None, None) => ProjectArgs::Fail(project_help(None)),
    }
}

/// `project help [command]`: a subcommand's help, the project's with no name, and the project's help as a failure
/// for a name that is no subcommand (Commander dispatches it, finds nothing, and prints help as an error).
fn help_command(name: Option<&str>) -> ProjectArgs {
    match name {
        None => ProjectArgs::Help(project_help(None)),
        Some(name) if SUBCOMMANDS.contains(&name) => ProjectArgs::Help(project_help(Some(name))),
        Some(_) => ProjectArgs::Fail(project_help(None)),
    }
}

/// The leaf `name` given the project level's operands after its name and its unknown list, which the leaf parses
/// again with its own options (`-j`/`--json` on `list`, `--base` and `--kind` on `register`).
fn parse_leaf(name: &str, operands: &[String], unknown: &[String]) -> ProjectArgs {
    let pass = parse_options(unknown, Some(name));
    let operands: Vec<&String> = operands.iter().chain(&pass.operands).collect();
    if pass.unknown.iter().any(|arg| is_help(arg)) {
        return ProjectArgs::Help(project_help(Some(name)));
    }
    if let Some(error) = pass.value_error {
        return ProjectArgs::Fail(error);
    }
    if let Some(option) = pass.unknown.first() {
        return ProjectArgs::Fail(format!("error: unknown option '{option}'\n"));
    }
    let expected = usize::from(name != "list");
    if operands.len() < expected {
        let argument = if name == "register" { "folder" } else { "path" };
        return ProjectArgs::Fail(format!("error: missing required argument '{argument}'\n"));
    }
    if operands.len() > expected {
        let plural = if expected == 1 { "" } else { "s" };
        return ProjectArgs::Fail(format!(
            "error: too many arguments for '{name}'. Expected {expected} argument{plural} but got {}.\n",
            operands.len()
        ));
    }
    let path = || operands[0].clone();
    match name {
        "seed" => ProjectArgs::Seed(path()),
        "register" => match pass.base {
            Some(base) => ProjectArgs::Register { folder: path(), base, kind: pass.kind },
            None => ProjectArgs::Fail("error: required option '--base <base>' not specified\n".into()),
        },
        "pin" => ProjectArgs::Pin(path()),
        "unpin" => ProjectArgs::Unpin(path()),
        "remove" => ProjectArgs::Remove(path()),
        _ => ProjectArgs::List { json: pass.json },
    }
}

mod options;
use options::{parse_options, is_help};
