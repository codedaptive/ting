// codechi:test rit
//! Public cli::run reaches the real commands; no spawned binary or process-wide capture.

use ::cli::run;

#[test]
fn rit_no_command_or_an_unknown_command_fails() {
    assert_eq!(run(::std::sync::Arc::new(::source_files::DiskFileSource), vec![]), 1);
    assert_eq!(run(::std::sync::Arc::new(::source_files::DiskFileSource), vec!["bogus".to_string()]), 1);
    assert_eq!(run(::std::sync::Arc::new(::source_files::DiskFileSource), vec!["--mcp".to_string()]), 1);
}

#[test]
fn rit_serve_without_mcp_succeeds_without_reading_stdin() {
    assert_eq!(run(::std::sync::Arc::new(::source_files::DiskFileSource), vec!["serve".to_string()]), 0);
}

#[test]
fn rit_botlink_runs_the_botlink_command() {
    assert_eq!(run(::std::sync::Arc::new(::source_files::DiskFileSource), vec!["botlink".to_string(), "fetch".to_string()]), 64);
}

#[test]
fn rit_color_flags_are_removed_before_dispatch() {
    // An unknown option also gives 1; crates/tessera/tests/validation/server/nav/listing.rs compares the full outcome with no arguments.
    assert_eq!(run(::std::sync::Arc::new(::source_files::DiskFileSource), vec!["--no-color".to_string()]), 1);
    assert_eq!(
        run(::std::sync::Arc::new(::source_files::DiskFileSource), vec!["--color".to_string(), "--no-color".to_string()]),
        1
    );
    assert_eq!(run(::std::sync::Arc::new(::source_files::DiskFileSource), vec!["bogus".to_string(), "--color".to_string()]), 1);
}

#[test]
fn rit_help_words_dispatch_through_the_help_route() {
    // Before the arms, `--help`, `-h` and `help` were an unknown option or command (1).
    assert_eq!(run(::std::sync::Arc::new(::source_files::DiskFileSource), vec!["--help".to_string()]), 0);
    assert_eq!(run(::std::sync::Arc::new(::source_files::DiskFileSource), vec!["-h".to_string()]), 0);
    assert_eq!(run(::std::sync::Arc::new(::source_files::DiskFileSource), vec!["help".to_string()]), 0);
    // `help node` is `node --help` (0); `help bogus` is the unknown command error (1).
    assert_eq!(run(::std::sync::Arc::new(::source_files::DiskFileSource), vec!["help".to_string(), "node".to_string()]), 0);
    assert_eq!(run(::std::sync::Arc::new(::source_files::DiskFileSource), vec!["help".to_string(), "bogus".to_string()]), 1);
}

#[test]
fn rit_status_and_checkpoint_dispatch_to_their_commands() {
    // Before the arms, both were unknown commands (1); help needs no index and answers 0.
    assert_eq!(run(::std::sync::Arc::new(::source_files::DiskFileSource), vec!["status".to_string(), "--help".to_string()]), 0);
    assert_eq!(run(::std::sync::Arc::new(::source_files::DiskFileSource), vec!["checkpoint".to_string(), "--help".to_string()]), 0);
}

