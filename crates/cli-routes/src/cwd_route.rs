//! `cwd_route`: which command runs from the working directory for a command word, and with which arguments.

use std::io::Write;
use std::path::Path;

use ::cli_support::Glyphs;

/// A command that takes its arguments, the working directory, the terminal's glyphs, stdout and stderr.
pub type CwdCommand = fn(&[String], &Path, &Glyphs, &mut dyn Write, &mut dyn Write) -> i32;

/// The command `command` names and the arguments it gets, or `None` for a word that is not one of them: `status`,
/// `checkpoint`, `unlock`, `version`, `grep`, `blast`, `suspects`, `orphans`, `symbol`, `symbols-in`, `changed`,
/// `references`, `reachable`, `orphaned-by`, `module-path`, `imports`, `inline-check`, `implementations`, `cycles`,
/// `explore` and `context` get `args`; the fork's version spellings `-v`, `-version`, `--version` and `-V` run
/// `version` with no arguments, whatever follows them (codegraph.ts:170-173, commander's `.version`).
pub fn cwd_route(command: &str, args: &[String]) -> Option<(CwdCommand, Vec<String>)> {
    let named: CwdCommand = match command {
        "status" => ::cli_index::status_command,
        "checkpoint" => ::cli_nav::checkpoint_command::checkpoint_command,
        "unlock" => ::cli_index::unlock_command,
        "version" => ::cli_index::version_command,
        "grep" => ::cli_host::grep_command,
        "blast" => ::cli_host::blast_command,
        "suspects" => ::cli_host::suspects_command,
        "orphans" => ::cli_host::tool_forms::orphans_command,
        "symbol" => ::cli_host::tool_forms::symbol_command,
        "symbols-in" => ::cli_host::tool_forms::symbols_in_command,
        "changed" => ::cli_host::tool_forms::changed_command,
        "references" => ::cli_host::tool_forms::references_command,
        "refactor-candidates" => ::cli_host::tool_forms::refactor::command,
        "reachable" => ::cli_host::tool_forms::reachable_command,
        "orphaned-by" => ::cli_host::tool_forms::orphaned_by_command,
        "module-path" => ::cli_host::tool_forms::module_path_command,
        "imports" => ::cli_host::tool_forms::imports_command,
        "inline-check" => ::cli_host::tool_forms::inline_check_command,
        "implementations" => ::cli_nav::nav_commands::implementations_command,
        "cycles" => ::cli_nav::nav_commands::cycles_command,
        "explore" => ::cli_nav::explore_commands::explore_command,
        "context" => ::cli_nav::explore_commands::context_command,
        "-v" | "-version" | "--version" | "-V" => return Some((::cli_index::version_command, Vec::new())),
        _ => return None,
    };
    Some((named, args.to_vec()))
}
