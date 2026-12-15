//! The `install` and `uninstall` commands through cli's public `run_install` into cli-host's commands: they stop
//! at argument handling, so nothing is placed or removed on the machine running them.

use ::shared::PROGRAM_NAME;

/// Runs `command words` as the binary would, and returns its exit code, stdout and stderr.
fn run(command: &str, words: &[&str]) -> (i32, String, String) {
    let args: Vec<String> = words.iter().map(|w| w.to_string()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = ::cli_routes::run_install(Box::new(cli_host_server::ProcessInstallSystem), command, &args, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

pub(super) fn usage() {
    crate::cases::table(&[("install", ()), ("uninstall", ())], |command, _| {
        let (code, out, err) = run(command, &["--help"]);
        assert_eq!((code, err.as_str()), (0, ""));
        assert!(out.starts_with(&format!("Usage: {PROGRAM_NAME} {command} [options]\n")), "{out}");
    });
}

pub(crate) fn rit_install_unknown_option_is_refused_by_the_argument_parser() {
    let (code, out, err) = run("install", &["--bogus"]);
    assert_eq!((code, out.as_str(), err.as_str()), (1, "", "error: unknown option '--bogus'\n"));
}
