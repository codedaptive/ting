// codechi:test rit
//! `inline-check`'s missing-operand refusal and its help through its command function, both answered before any server
//! contact; the other refusal wordings are `parse_xiu_cli_args_tests.rs`'s. Its answers through the server are the
//! integration tests in crates/tessera/tests/server/xiu_part_c.rs.

use super::inline_check_command::inline_check_command;
use cli_support::ASCII_GLYPHS;
use shared::test_support::TempDir;
use shared::PROGRAM_NAME;

#[test]
fn zut_inline_check_command_refuses_a_missing_symbol() {
    let cwd = TempDir::new("cli-xiu-inline-check-refusals");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = inline_check_command(&[], &cwd.path, &ASCII_GLYPHS, &mut out, &mut err);
    let got = (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
    assert_eq!(got, (1, String::new(), "error: missing required argument 'symbol'\n".to_string()));
}

#[test]
fn zut_inline_check_command_prints_help() {
    let cwd = TempDir::new("cli-xiu-inline-check-help");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = inline_check_command(&["--help".to_string()], &cwd.path, &ASCII_GLYPHS, &mut out, &mut err);
    let got = (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
    let help = format!(
        "Usage: {PROGRAM_NAME} inline-check [options] <symbol>\n\n\
         Whether one function or method can be inlined (same answer as the inline_check\n\
         MCP tool)\n\n\
         Options:\n\
         \x20 -p, --path <path>  Project path (default: the nearest indexed project at or\n\
         \x20                    above the current directory)\n\
         \x20 --json             Output as JSON\n\
         \x20 -h, --help         display help for command\n"
    );
    assert_eq!(got, (0, help, String::new()));
}
