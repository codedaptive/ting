use ::shared::PROGRAM_NAME;

const REGISTRATION: &str = "Records nothing: a folder's chain comes from version control";

const PROJECT_HELP_BODY: [&str; 19] = [
    "",
    "List, seed, pin, unpin or unregister the projects Ting manages",
    "",
    "Options:",
    "  -h, --help                   display help for command",
    "",
    "Commands:",
    "  list [options]               List registered projects",
    "  seed <path>                  Records nothing: a folder's chain comes from",
    "                               version control",
    "  register [options] <folder>  Records nothing: a folder's chain comes from",
    "                               version control",
    "  pin <path>                   Records nothing: a folder's chain comes from",
    "                               version control",
    "  unpin <path>                 Records nothing: a folder's chain comes from",
    "                               version control",
    "  remove <path>                Unregister a project (deletes nothing)",
    "  help [command]               display help for command",
    "",
];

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
        Some(name @ ("seed" | "pin" | "unpin")) => leaf(name, REGISTRATION),
        Some("register") => format!(
            "Usage: {PROGRAM_NAME} project register [options] <folder>\n\n{REGISTRATION}\n\nOptions:\n  \
             --base <base>  the working copy the folder is registered over\n  --kind <kind>  overlay or index \
             (default: overlay)\n  -h, --help     display help for command\n"
        ),
        Some("remove") => leaf("remove", "Unregister a project (deletes nothing)"),
        _ => format!("Usage: {PROGRAM_NAME} project [options] [command]\n{}", PROJECT_HELP_BODY.join("\n")),
    }
}
