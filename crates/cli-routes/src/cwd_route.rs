//! `cwd_route`: which command runs from the working directory for a command word, and with which arguments.

use std::io::Write;
use std::path::Path;

use ::cli_support_terminal::Glyphs;

/// A command that takes its arguments, the working directory, the terminal's glyphs, stdout and stderr.
pub enum CwdCommand {
    Local(fn(&[String], &Path, &Glyphs, &mut dyn Write, &mut dyn Write) -> i32),
    Remote(fn(&cli_support_requests::Server, &[String], &Path, &Glyphs, &mut dyn Write, &mut dyn Write) -> i32),
}

/// The command `command` names and the arguments it gets, or `None` for a word that is not one of them: `status`,
/// `checkpoint`, `unlock`, `version`, `grep`, `blast`, `suspects`, `orphans`, `symbol`, `symbols-in`, `changed`,
/// `references`, `reachable`, `orphaned-by`, `module-path`, `imports`, `inline-check`, `implementations`, `cycles`,
/// `explore` and `context` get `args`; the fork's version spellings `-v`, `-version`, `--version` and `-V` run
/// `version` with no arguments, whatever follows them (codegraph.ts:170-173, commander's `.version`).
pub fn cwd_route(command: &str, args: &[String]) -> Option<(CwdCommand, Vec<String>)> {
    let named = match command {
        "status" => ::cli_index_status::status_command,
        "checkpoint" => ::cli_nav_checkpoint::checkpoint_command,
        "unlock" => return Some((CwdCommand::Local(::cli_index_small::unlock_command), args.to_vec())),
        "version" => return Some((CwdCommand::Local(::cli_index_small::version_command), args.to_vec())),
        "grep" => ::cli_host_grep::grep_command,
        "blast" => ::cli_host_checks::blast_command,
        "suspects" => ::cli_host_checks::suspects_command,
        "orphans" => ::cli_host_checks::orphans_command,
        "symbol" => ::cli_host_xiu::symbol_command,
        "symbols-in" => ::cli_host_xiu::symbols_in_command,
        "changed" => ::cli_host_xiu::changed_command,
        "references" => ::cli_host_xiu::references_command,
        "refactor-candidates" => ::cli_host::command,
        "reachable" => ::cli_host_xiu::reachable_command,
        "orphaned-by" => ::cli_host_xiu::orphaned_by_command,
        "module-path" => ::cli_host_xiu::module_path_command,
        "imports" => ::cli_host_xiu::imports_command,
        "inline-check" => ::cli_host_xiu::inline_check_command,
        "implementations" => ::cli_nav_hierarchy::implementations_command,
        "cycles" => ::cli_nav_cycles::cycles_command,
        "explore" => ::cli_nav_context::explore_command,
        "context" => ::cli_nav_context::context_command,
        "-v" | "-version" | "--version" | "-V" => return Some((CwdCommand::Local(::cli_index_small::version_command), Vec::new())),
        _ => return None,
    };
    Some((CwdCommand::Remote(named), args.to_vec()))
}
