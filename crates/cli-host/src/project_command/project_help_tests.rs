// codechi:test zut
use super::project_help::project_help;
use ::shared::PROGRAM_NAME;

#[test]
fn zut_project_help_text() {
    assert_eq!(project_help(None), format!("Usage: {PROGRAM_NAME} project [options] [command]\n\nList, seed, pin, unpin or unregister the projects Ting manages\n\nOptions:\n  -h, --help                   display help for command\n\nCommands:\n  list [options]               List registered projects\n  seed <path>                  Records nothing: a folder's chain comes from\n                               version control\n  register [options] <folder>  Records nothing: a folder's chain comes from\n                               version control\n  pin <path>                   Records nothing: a folder's chain comes from\n                               version control\n  unpin <path>                 Records nothing: a folder's chain comes from\n                               version control\n  remove <path>                Unregister a project (deletes nothing)\n  help [command]               display help for command\n"));
}

#[test]
fn zut_list_help_text() {
    assert_eq!(project_help(Some("list")), format!("Usage: {PROGRAM_NAME} project list [options]\n\nList registered projects\n\nOptions:\n  -j, --json  Output as JSON\n  -h, --help  display help for command\n"));
}

#[test]
fn zut_seed_help_text() {
    assert_eq!(project_help(Some("seed")), format!("Usage: {PROGRAM_NAME} project seed [options] <path>\n\nRecords nothing: a folder's chain comes from version control\n\nOptions:\n  -h, --help  display help for command\n"));
}

#[test]
fn zut_register_help_text() {
    assert_eq!(project_help(Some("register")), format!("Usage: {PROGRAM_NAME} project register [options] <folder>\n\nRecords nothing: a folder's chain comes from version control\n\nOptions:\n  --base <base>  the working copy the folder is registered over\n  --kind <kind>  overlay or index (default: overlay)\n  -h, --help     display help for command\n"));
}

#[test]
fn zut_pin_help_text() {
    assert_eq!(project_help(Some("pin")), format!("Usage: {PROGRAM_NAME} project pin [options] <path>\n\nRecords nothing: a folder's chain comes from version control\n\nOptions:\n  -h, --help  display help for command\n"));
}

#[test]
fn zut_unpin_help_text() {
    assert_eq!(project_help(Some("unpin")), format!("Usage: {PROGRAM_NAME} project unpin [options] <path>\n\nRecords nothing: a folder's chain comes from version control\n\nOptions:\n  -h, --help  display help for command\n"));
}

#[test]
fn zut_remove_help_text() {
    assert_eq!(project_help(Some("remove")), format!("Usage: {PROGRAM_NAME} project remove [options] <path>\n\nUnregister a project (deletes nothing)\n\nOptions:\n  -h, --help  display help for command\n"));
}
