//! `project_help`: the help texts of `project` and its subcommands.

use ::shared::PROGRAM_NAME;

/// The project help after its usage line, one entry per line. Commander pads every term to the longest
/// (`register [options] <folder>`), puts the descriptions 2 columns past it and wraps them at 80 columns, indenting
/// the continuation lines under the description column.
const PROJECT_HELP_BODY: [&str; 19] = [
    "",
    "List, seed, pin, unpin or unregister the projects Ting manages",
    "",
    "Options:",
    "  -h, --help                   display help for command",
    "",
    "Commands:",
    "  list [options]               List registered projects",
    "  seed <path>                  Give a worktree an index now, copied from its",
    "                               nearest sibling worktree that has one (exit 0",
    "                               indexed, 3 no sibling has one, 1 failed)",
    "  register [options] <folder>  Register a folder over a base (overlay unless",
    "                               --kind index; does not pin)",
    "  pin <path>                   Keep a project open in the Ting MCP server",
    "                               (never idle-released)",
    "  unpin <path>                 Let a pinned project be idle-released again",
    "  remove <path>                Unregister a project (deletes nothing)",
    "  help [command]               display help for command",
    "",
];

/// What Commander 14 prints for `project --help` (None) or `project <subcommand> --help` (`list`, `seed`,
/// `register`, `pin`, `unpin`, `remove`; any other name gets the project's help), at 80 columns (the fork's texts,
/// `extension.ts:35-72` at `4fdda779`, except `register`, this binary's own, spec rule 11), with this binary's name
/// where the fork prints `codegraph`. The pin texts are the fork's at `4fdda779`: this pin does not seed a worktree first,
/// so they leave out the installed fork's "a worktree with no index is seeded first".
pub(crate) fn project_help(subcommand: Option<&str>) -> String {
    let leaf = |name: &str, description: &str| {
        format!(
            "Usage: {PROGRAM_NAME} project {name} [options] <path>\n\n{description}\n\nOptions:\n  -h, --help  display \
             help for command\n"
        )
    };
    match subcommand {
        Some("list") => format!(
            "Usage: {PROGRAM_NAME} project list [options]\n\nList registered projects\n\nOptions:\n  -j, --json  Output \
             as JSON\n  -h, --help  display help for command\n"
        ),
        Some("seed") => format!(
            "Usage: {PROGRAM_NAME} project seed [options] <path>\n\nGive a worktree an index now, copied from its \
             nearest sibling worktree that has\none (exit 0 indexed, 3 no sibling has one, 1 failed)\n\nOptions:\n  \
             -h, --help  display help for command\n"
        ),
        Some("register") => format!(
            "Usage: {PROGRAM_NAME} project register [options] <folder>\n\nRegister a folder over a base (overlay \
             unless --kind index; does not pin)\n\nOptions:\n  --base <base>  the working copy the folder is \
             registered over\n  --kind <kind>  overlay or index (default: overlay)\n  -h, --help     display help \
             for command\n"
        ),
        Some("pin") => leaf("pin", "Keep a project open in the Ting MCP server (never idle-released)"),
        Some("unpin") => leaf("unpin", "Let a pinned project be idle-released again"),
        Some("remove") => leaf("remove", "Unregister a project (deletes nothing)"),
        _ => format!("Usage: {PROGRAM_NAME} project [options] [command]\n{}", PROJECT_HELP_BODY.join("\n")),
    }
}
