//! Missing operands and help are handled before a server is needed.
use cli_host_xiu::*;
use cli_support_terminal::{Glyphs, ASCII_GLYPHS};
use shared::{test_support::TempDir, PROGRAM_NAME};
use std::{io::Write, path::Path};

type Command = fn(&cli_support_requests::Server, &[String], &Path, &Glyphs, &mut dyn Write, &mut dyn Write) -> i32;

#[test]
fn each_command_names_its_required_operand_and_accepts_help_without_it() {
    let cwd = TempDir::new("xiu-options");
    let forms: &[(&str, Command, &str)] = &[
        ("imports", imports_command, "file"),
        ("symbols-in", symbols_in_command, "file"),
        ("references", references_command, "symbol"),
        ("reachable", reachable_command, "symbol"),
        ("inline-check", inline_check_command, "symbol"),
        ("symbol", symbol_command, "symbol"),
        ("changed", changed_command, "paths"),
        ("orphaned-by", orphaned_by_command, "symbols"),
        ("module-path", module_path_command, "file"),
    ];
    for &(name, run, operand) in forms {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert_eq!(run(&cli_request_fake::no_contact(), &[], &cwd.path, &ASCII_GLYPHS, &mut out, &mut err), 1, "{name}");
        assert_eq!(err, format!("error: missing required argument '{operand}'\n").as_bytes(), "{name}");
        assert!(out.is_empty());
        err.clear();
        assert_eq!(run(&cli_request_fake::no_contact(), &["--help".into()], &cwd.path, &ASCII_GLYPHS, &mut out, &mut err), 0, "{name}");
        assert!(err.is_empty());
        assert!(out.starts_with(format!("Usage: {PROGRAM_NAME} {name} ").as_bytes()), "{name}");
    }
}

#[test]
fn zut_module_path_command_refuses_missing_and_extra_operands() {
    let cwd = TempDir::new("cli-xiu-module-path-refusals");
    let rows: [(&[&str], &str); 2] = [
        (&["src/a.rs"], "error: missing required argument 'language'\n"),
        (
            &["src/a.rs", "rust", "extra"],
            "error: too many arguments for 'module-path'. Expected 2 arguments but got 3.\n",
        ),
    ];
    for (words, want) in rows {
        let args: Vec<String> = words.iter().map(|word| word.to_string()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = module_path_command(&cli_request_fake::no_contact(), &args, &cwd.path, &ASCII_GLYPHS, &mut out, &mut err);
        let got = (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
        assert_eq!(got, (1, String::new(), want.to_string()), "{words:?}");
    }
}
