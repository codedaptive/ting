// codechi:test rit
//! `changed`'s missing-operand refusal and its help through its command function, both answered before any server
//! contact; the other refusal wordings are `parse_xiu_cli_args_tests.rs`'s. Its answers through the server are the
//! integration tests in crates/tessera/tests/cli/xiu_commands.rs.

use super::changed_command::changed_command;
use cli_support::ASCII_GLYPHS;
use shared::test_support::TempDir;
use shared::PROGRAM_NAME;

#[test]
fn zut_changed_command_refuses_missing_paths() {
    let cwd = TempDir::new("cli-xiu-changed-refusals");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = changed_command(&[], &cwd.path, &ASCII_GLYPHS, &mut out, &mut err);
    let got = (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
    assert_eq!(got, (1, String::new(), "error: missing required argument 'paths'\n".to_string()));
}

#[test]
fn zut_changed_command_prints_help() {
    let cwd = TempDir::new("cli-xiu-changed-help");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = changed_command(&["--help".to_string()], &cwd.path, &ASCII_GLYPHS, &mut out, &mut err);
    let got = (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
    let help = format!(
        "Usage: {PROGRAM_NAME} changed [options] <paths...>\n\n\
         Re-read changed files into the index now and list the paths accepted and refused\n\
         (same answer as the changed MCP tool)\n\n\
         Options:\n\
         \x20 -p, --path <path>  Project path (default: the nearest indexed project at or\n\
         \x20                    above the current directory)\n\
         \x20 --json             Output as JSON\n\
         \x20 -h, --help         display help for command\n"
    );
    assert_eq!(got, (0, help, String::new()));
}
