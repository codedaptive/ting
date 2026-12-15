use cli_host::command;
use cli_support_terminal::ASCII_GLYPHS;
use std::path::Path;

#[test]
fn refactor_flags() {
    for (flags, code) in [
        (vec!["--unit", "a", "b", "--unit", "c", "--all", "--json", "--help"], 0),
        (vec!["--unit", "--all"], 1),
        (vec!["--bogus"], 1),
    ] {
        let (mut out, mut err) = (vec![], vec![]);
        let args: Vec<_> = flags.into_iter().map(String::from).collect();
        assert_eq!(
            command(&cli_request_fake::no_contact(), &args, Path::new("/unused"), &ASCII_GLYPHS, &mut out, &mut err),
            code
        );
        assert_eq!(err.is_empty(), code == 0);
        assert_eq!(out.is_empty(), code != 0);
    }
}
