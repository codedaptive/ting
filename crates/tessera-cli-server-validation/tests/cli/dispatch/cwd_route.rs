//! The public CLI cwd entry point selects and runs the real command with supplied output streams.

use ::cli_support_terminal::ASCII_GLYPHS;
use ::shared::PROGRAM_NAME;
use std::path::Path;

/// Runs what `word args` routes to, as the binary would, and returns its exit code, stdout and stderr.
fn routed(word: &str, args: &[&str]) -> (i32, String, String) {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = ::cli_routes::run_cwd_command(
        &cli_request_fake::no_contact(),
        word,
        &args,
        Path::new("/ccting-cli-route-tests-no-index"),
        &ASCII_GLYPHS,
        &mut out,
        &mut err,
    )
    .unwrap_or_else(|| panic!("{word} has no route"));
    (
        code,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

fn assert_version((code, out, err): (i32, String, String)) {
    assert_eq!(code, 0);
    assert!(err.is_empty(), "{err}");
    let prefix = format!("{} (", env!("CARGO_PKG_VERSION"));
    let commit = out.strip_prefix(&prefix).and_then(|s| s.strip_suffix(")\n")).unwrap();
    // build.rs stamps `git rev-parse --short=12 HEAD`; its "unknown" fallback must not pass.
    assert!(
        commit.len() == 12 && commit.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')),
        "{out:?}"
    );
}

pub(crate) fn rit_every_version_spelling_prints_the_version_and_commit() {
    // Fork 4fdda779 __tests__/cli-version.test.ts: version, -v, -version, --version and -V.
    for spelling in ["version", "-v", "-version", "--version", "-V"] {
        assert_version(routed(spelling, &[]));
    }
}

pub(crate) fn rit_the_version_flags_ignore_what_follows_but_the_subcommand_does_not() {
    // The fork intercepts -v and -version before parsing (codegraph.ts:170-173); `version` takes no arguments.
    assert_version(routed("-v", &["extra"]));
    assert_version(routed("--version", &["--bogus"]));
    let (code, out, err) = routed("version", &["extra"]);
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(
        err.starts_with("error: too many arguments for 'version'"),
        "{err}"
    );
}

/// Each help route prints its own commander usage line without starting a server.
pub(super) fn usage() {
    let rows = [
        ("unlock", "[path]"),
        ("implementations", "<symbol>"),
        ("cycles", "[path]"),
        ("explore", "<query...>"),
        ("context", "<task...>"),
    ];
    crate::cases::table(&rows, |command, operand| {
        let (code, out, err) = routed(command, &["--help"]);
        assert_eq!((code, err.as_str()), (0, ""));
        assert!(out.starts_with(&format!("Usage: {PROGRAM_NAME} {command} [options] {operand}\n")), "{out}");
    });
}

pub(crate) fn rit_grep_blast_and_suspects_are_routed() {
    let (code, out, err) = routed("grep", &[]);
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(err.contains(&format!("usage: {PROGRAM_NAME} grep <pattern>")), "{err}");
    let (code, out, err) = routed("blast", &["foo"]);
    assert_eq!((code, out.as_str()), (1, ""));
    assert_eq!(
        err,
        "error: too many arguments for 'blast'. Expected 0 arguments but got 1.\n"
    );
    // Each route is proved by a refusal its command makes before it asks the machine server: a test binary cannot
    // start that server (it would start itself), and the default state dir is the user's.
    let (code, out, err) = routed("suspects", &["-l", "0"]);
    assert_eq!((code, out.as_str()), (1, ""));
    assert_eq!(err, "✗ --limit must be a positive integer or \"all\", got \"0\".\n");
}

pub(crate) fn rit_orphans_is_routed() {
    // Orphans refuses a missing `--base` before it asks the machine server, so that refusal proves the
    // route.
    let (code, out, err) = routed("orphans", &[]);
    assert_eq!((code, out.as_str()), (1, ""));
    assert_eq!(
        err,
        "✗ --base <ref> is required: orphans lists the symbols added since the merge base of that ref and HEAD\n"
    );
}

pub(crate) fn rit_status_and_checkpoint_keep_their_own_commands() {
    let (_, status_help, _) = routed("status", &["--help"]);
    let (_, checkpoint_help, _) = routed("checkpoint", &["--help"]);
    assert!(
        status_help.starts_with(&format!("Usage: {PROGRAM_NAME} status")),
        "{status_help}"
    );
    assert!(
        checkpoint_help.starts_with(&format!("Usage: {PROGRAM_NAME} checkpoint")),
        "{checkpoint_help}"
    );
}
