// codechi:test zut
//! The public CLI cwd entry point selects and runs the real command with supplied output streams.

use ::cli_support::ASCII_GLYPHS;
use ::shared::PROGRAM_NAME;
use std::path::Path;

/// Runs what `word args` routes to, as the binary would, and returns its exit code, stdout and stderr.
fn routed(word: &str, args: &[&str]) -> (i32, String, String) {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = ::cli::run_cwd_command(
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

#[test]
fn rit_every_version_spelling_prints_the_version_and_commit() {
    // Fork 4fdda779 __tests__/cli-version.test.ts: version, -v, -version, --version and -V.
    for spelling in ["version", "-v", "-version", "--version", "-V"] {
        assert_version(routed(spelling, &[]));
    }
}

#[test]
fn rit_the_version_flags_ignore_what_follows_but_the_subcommand_does_not() {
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

#[test]
fn rit_unlock_reaches_the_unlock_command() {
    let (code, out, err) = routed("unlock", &["--help"]);
    assert_eq!((code, err.as_str()), (0, ""));
    assert!(
        out.starts_with(&format!("Usage: {PROGRAM_NAME} unlock [options] [path]\n")),
        "{out}"
    );
}

#[test]
fn rit_grep_blast_and_suspects_are_routed() {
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

#[test]
fn rit_orphans_is_routed() {
    // Orphans refuses a missing `--base` before it asks the machine server, so that refusal proves the
    // route.
    let (code, out, err) = routed("orphans", &[]);
    assert_eq!((code, out.as_str()), (1, ""));
    assert_eq!(
        err,
        "✗ --base <ref> is required: orphans lists the symbols added since the merge base of that ref and HEAD\n"
    );
}

#[test]
fn rit_implementations_and_cycles_reach_their_commands() {
    let (code, out, err) = routed("implementations", &["--help"]);
    assert_eq!((code, err.as_str()), (0, ""));
    assert!(
        out.starts_with(&format!("Usage: {PROGRAM_NAME} implementations [options] <symbol>\n")),
        "{out}"
    );
    let (code, out, err) = routed("cycles", &["--help"]);
    assert_eq!((code, err.as_str()), (0, ""));
    assert!(
        out.starts_with(&format!("Usage: {PROGRAM_NAME} cycles [options] [path]\n")),
        "{out}"
    );
}

#[test]
fn rit_explore_and_context_reach_their_commands() {
    // Before the routes both were unknown commands; each prints its own commander usage line.
    let (code, out, err) = routed("explore", &["--help"]);
    assert_eq!((code, err.as_str()), (0, ""));
    assert!(
        out.starts_with(&format!("Usage: {PROGRAM_NAME} explore [options] <query...>\n")),
        "{out}"
    );
    let (code, out, err) = routed("context", &["--help"]);
    assert_eq!((code, err.as_str()), (0, ""));
    assert!(
        out.starts_with(&format!("Usage: {PROGRAM_NAME} context [options] <task...>\n")),
        "{out}"
    );
}

#[test]
fn rit_status_and_checkpoint_keep_their_own_commands() {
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
