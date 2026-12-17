// codechi:test zut
use super::project_help::project_help;
use ::shared::PROGRAM_NAME;

#[test]
fn zut_project_help_text() {
    assert_eq!(project_help(None), format!("Usage: {PROGRAM_NAME} project [options] [command]\n\nList, seed, pin, unpin or unregister the projects Ting manages\n\nOptions:\n  -h, --help                   display help for command\n\nCommands:\n  list [options]               List registered projects\n  seed <path>                  Give a worktree an index now, copied from its\n                               nearest sibling worktree that has one (exit 0\n                               indexed, 3 no sibling has one, 1 failed)\n  register [options] <folder>  Register a folder over a base (overlay unless\n                               --kind index; does not pin)\n  pin <path>                   Keep a project open in the Ting MCP server\n                               (never idle-released)\n  unpin <path>                 Let a pinned project be idle-released again\n  remove <path>                Unregister a project (deletes nothing)\n  help [command]               display help for command\n"));
}

#[test]
fn zut_list_help_text() {
    assert_eq!(project_help(Some("list")), format!("Usage: {PROGRAM_NAME} project list [options]\n\nList registered projects\n\nOptions:\n  -j, --json  Output as JSON\n  -h, --help  display help for command\n"));
}

#[test]
fn zut_seed_help_text() {
    assert_eq!(project_help(Some("seed")), format!("Usage: {PROGRAM_NAME} project seed [options] <path>\n\nGive a worktree an index now, copied from its nearest sibling worktree that has\none (exit 0 indexed, 3 no sibling has one, 1 failed)\n\nOptions:\n  -h, --help  display help for command\n"));
}

#[test]
fn zut_register_help_text() {
    assert_eq!(project_help(Some("register")), format!("Usage: {PROGRAM_NAME} project register [options] <folder>\n\nRegister a folder over a base (overlay unless --kind index; does not pin)\n\nOptions:\n  --base <base>  the working copy the folder is registered over\n  --kind <kind>  overlay or index (default: overlay)\n  -h, --help     display help for command\n"));
}

#[test]
fn zut_pin_help_text() {
    assert_eq!(project_help(Some("pin")), format!("Usage: {PROGRAM_NAME} project pin [options] <path>\n\nKeep a project open in the Ting MCP server (never idle-released)\n\nOptions:\n  -h, --help  display help for command\n"));
}

#[test]
fn zut_unpin_help_text() {
    assert_eq!(project_help(Some("unpin")), format!("Usage: {PROGRAM_NAME} project unpin [options] <path>\n\nLet a pinned project be idle-released again\n\nOptions:\n  -h, --help  display help for command\n"));
}

#[test]
fn zut_remove_help_text() {
    assert_eq!(project_help(Some("remove")), format!("Usage: {PROGRAM_NAME} project remove [options] <path>\n\nUnregister a project (deletes nothing)\n\nOptions:\n  -h, --help  display help for command\n"));
}
