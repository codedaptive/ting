// codechi:test rit
use super::command_help;
use shared::PROGRAM_NAME;

#[test]
fn zut_command_help() {
    let options = [
        ("--stop", "Stop the running Ting server"),
        ("-h, --help", "display help for command"),
    ];
    for (command, usage) in [
        ("daemon", "daemon|daemons [options]\n\nShow the running Ting MCP server (one per machine) and optionally stop it"),
        ("no-such-command", "no-such-command [options]"),
    ] {
        let expected = format!(
            "Usage: {PROGRAM_NAME} {usage}\n\nOptions:\n\
            \x20 --stop      Stop the running Ting server\n\
            \x20 -h, --help  display help for command\n"
        );
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = command_help(command, &options, &mut out, &mut err);
        assert_eq!((code, out, err), (0, expected.into_bytes(), vec![]), "{command}");
    }
}
