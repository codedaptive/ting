// codechi:test rit
//! `symbols-in`'s missing-operand refusal and its help through its command function, both answered before any server
//! contact; the other refusal wordings are `parse_xiu_cli_args_tests.rs`'s. Its answers through the server are the
//! integration tests in crates/tessera/tests/cli/xiu_commands.rs.

use super::symbols_in_command::symbols_in_command;
use cli_support::ASCII_GLYPHS;
use shared::test_support::TempDir;
use shared::PROGRAM_NAME;

#[test]
fn zut_symbols_in_command_refuses_a_missing_file() {
    let cwd = TempDir::new("cli-xiu-symbols-in-refusals");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = symbols_in_command(&[], &cwd.path, &ASCII_GLYPHS, &mut out, &mut err);
    let got = (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
    assert_eq!(got, (1, String::new(), "error: missing required argument 'file'\n".to_string()));
}

#[test]
fn zut_symbols_in_command_prints_help() {
    let cwd = TempDir::new("cli-xiu-symbols-in-help");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = symbols_in_command(&["--help".to_string()], &cwd.path, &ASCII_GLYPHS, &mut out, &mut err);
    let got = (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
    let help = format!(
        "Usage: {PROGRAM_NAME} symbols-in [options] <file>\n\n\
         Every symbol of one file with its lines and byte spans, and the file's hash\n\
         (same answer as the symbols_in MCP tool)\n\n\
         Options:\n\
         \x20 -p, --path <path>  Project path (default: the nearest indexed project at or\n\
         \x20                    above the current directory)\n\
         \x20 --json             Output as JSON\n\
         \x20 -h, --help         display help for command\n"
    );
    assert_eq!(got, (0, help, String::new()));
}
