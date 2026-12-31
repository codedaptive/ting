// codechi:test rit
use crate::command_help_row;
use shared::PROGRAM_NAME;

#[test]
fn zut_command_help_row() {
    let symbol = "One symbol's place, byte span, file hash and source, by id or name (same answer as the \
                  symbol MCP tool)";
    let install = format!("Place the {PROGRAM_NAME} binary in ~/.local/bin and wire it into the detected harnesses");
    let daemon = "Show the running Ting MCP server (one per machine) and optionally stop it";
    let rows: [(&str, Option<(&str, String)>); 5] = [
        ("symbol", Some(("symbol [options] <symbol>", symbol.to_string()))),
        ("install", Some(("install [options]", install))),
        ("daemons", Some(("daemon|daemons [options]", daemon.to_string()))),
        ("symbols", None),
        ("nope", None),
    ];
    for (command, want) in rows {
        assert_eq!(command_help_row(command), want, "{command}");
    }
}
