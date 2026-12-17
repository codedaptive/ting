// codechi:test rit
//! `references`' missing-operand refusal and its help through its command function, both answered before any server
//! contact; the other refusal wordings are `parse_xiu_cli_args_tests.rs`'s. Its answers through the server are the
//! integration tests in crates/tessera/tests/server/xiu_part_b.rs.

use super::references_command::references_command;
use cli_support::ASCII_GLYPHS;
use shared::test_support::TempDir;
use shared::PROGRAM_NAME;

#[test]
fn zut_references_command_refuses_a_missing_symbol() {
    let cwd = TempDir::new("cli-xiu-references-refusals");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = references_command(&[], &cwd.path, &ASCII_GLYPHS, &mut out, &mut err);
    let got = (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
    assert_eq!(got, (1, String::new(), "error: missing required argument 'symbol'\n".to_string()));
}

#[test]
fn zut_references_command_prints_help() {
    let cwd = TempDir::new("cli-xiu-references-help");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = references_command(&["--help".to_string()], &cwd.path, &ASCII_GLYPHS, &mut out, &mut err);
    let got = (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
    let help = format!(
        "Usage: {PROGRAM_NAME} references [options] <symbol>\n\n\
         Every place where one symbol's own name is written, so that replacing each span\n\
         renames it (same answer as the references MCP tool)\n\n\
         Options:\n\
         \x20 -p, --path <path>  Project path (default: the nearest indexed project at or\n\
         \x20                    above the current directory)\n\
         \x20 --json             Output as JSON\n\
         \x20 -h, --help         display help for command\n"
    );
    assert_eq!(got, (0, help, String::new()));
}
