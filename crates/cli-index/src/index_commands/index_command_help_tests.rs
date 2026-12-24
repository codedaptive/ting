// codechi:test zut
use super::index_command_help;
use ::shared::PROGRAM_NAME;

#[test]
fn describes_only_the_commands_accepted_flags() {
    for command in ["init", "index", "uninit", "sync"] {
        let help = index_command_help(command);
        assert!(help.starts_with(&format!("Usage: {PROGRAM_NAME} {command} [options] [path]")));
        assert!(help.contains("-h, --help"));
        assert_eq!(help.contains("-q, --quiet"), command == "index" || command == "sync");
        assert_eq!(help.contains("-i, --index"), command == "init");
        if command == "uninit" {
            assert!(help.lines().any(|line| line == "Remove Ting's files from this folder's index and keep anything else"), "{help}");
        }
    }
}
