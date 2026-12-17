// codechi:test zut
//! Which command a word reaches with stdin, read from what that command prints and what it reads.

use super::stdin_route::stdin_route;

#[test]
fn zut_words_that_are_not_stdin_commands_have_no_route() {
    for word in ["explore", "context", "status", "bogus", "--stdin"] {
        assert!(stdin_route(word).is_none(), "{word}");
    }
}

mod integration {
    use super::super::stdin_route::stdin_route;
    use ::cli_support::ASCII_GLYPHS;
    use ::shared::PROGRAM_NAME;
    use std::io::Read;
    use std::path::Path;

    /// Stdin that fails every read with "stdin probe", so a command that reads it reports that.
    struct FailingStdin;

    impl Read for FailingStdin {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("stdin probe"))
        }
    }

    /// Runs what `word args` routes to from `cwd` on stdin `input`; its exit code, stdout and stderr.
    fn routed(word: &str, args: &[&str], cwd: &Path, input: &mut dyn Read) -> (i32, String, String) {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        let named = stdin_route(word).unwrap_or_else(|| panic!("{word} has no route"));
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = named(&args, cwd, &ASCII_GLYPHS, input, &mut out, &mut err);
        (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    #[test]
    fn rit_affected_reaches_the_affected_command() {
        let (code, out, err) = routed("affected", &["--help"], Path::new("/"), &mut std::io::empty());
        assert_eq!((code, err.as_str()), (0, ""));
        assert!(out.starts_with(&format!("Usage: {PROGRAM_NAME} affected [options] [files...]\n")), "{out}");
    }

    /// Under `--stdin` the failed read ends the command before it asks a server.
    #[test]
    fn rit_affected_reads_stdin_under_the_flag() {
        let (code, _, err) = routed("affected", &["--stdin"], Path::new("/"), &mut FailingStdin);
        assert_eq!(code, 1);
        assert!(err.contains("Affected analysis failed: stdin probe"), "{err}");
    }

    /// The missing operand is refused before stdin is read, so the failing stdin never shows.
    #[test]
    fn rit_parse_check_reaches_the_parse_check_command() {
        let (code, out, err) = routed("parse-check", &[], Path::new("/"), &mut FailingStdin);
        assert_eq!(
            (code, out.as_str(), err.as_str()),
            (1, "", "error: missing required argument 'path'\n")
        );
    }
}
