// codechi:test zut
//! `prompt-hook` when the working directory cannot be read: the arguments are answered first: help prints with 0,
//! an unknown option or a positional is refused with 1, and no arguments end silently with 0.

use super::prompt_hook_in::prompt_hook_in;
use ::cli_support::ASCII_GLYPHS;
use std::io::Read;

/// Fails the test if the hook reads its payload.
struct NeverRead;

impl Read for NeverRead {
    fn read(&mut self, _buf: &mut [u8]) -> std::io::Result<usize> {
        panic!("prompt-hook read its input");
    }
}

/// Runs `prompt-hook args` with a working directory that could not be read; the exit code, stdout and stderr.
fn without_cwd(args: &[&str]) -> (i32, String, String) {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let cwd = Err(std::io::Error::other("the working directory is gone"));
    let code = prompt_hook_in(&args, cwd, &mut NeverRead, &ASCII_GLYPHS, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn zut_no_arguments_and_no_directory_end_silently_with_0() {
    assert_eq!(without_cwd(&[]), (0, String::new(), String::new()));
}

/// The argument checks run in cli-host's `prompt_hook_command`, run here against the real cli-host crate.
mod integration {
    use super::without_cwd;
    use ::shared::PROGRAM_NAME;

    #[test]
    fn rit_help_still_prints_with_0_without_a_directory() {
        for help in ["--help", "-h"] {
            let (code, out, err) = without_cwd(&[help]);
            assert_eq!((code, err.as_str()), (0, ""), "{help}");
            assert!(out.starts_with(&format!("Usage: {PROGRAM_NAME} prompt-hook [options]\n")), "{help}: {out}");
        }
    }

    #[test]
    fn rit_an_unknown_option_is_still_refused_with_1_without_a_directory() {
        assert_eq!(without_cwd(&["--bogus"]), (1, String::new(), "error: unknown option '--bogus'\n".to_string()));
    }

    #[test]
    fn rit_a_positional_is_still_refused_with_1_without_a_directory() {
        let expected = "error: too many arguments for 'prompt-hook'. Expected 0 arguments but got 1.\n";
        assert_eq!(without_cwd(&["extra"]), (1, String::new(), expected.to_string()));
    }
}
