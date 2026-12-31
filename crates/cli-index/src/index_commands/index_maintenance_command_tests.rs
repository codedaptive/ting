// codechi:test rit
use super::index_maintenance_command;
use crate::initialized;
use ::cli_support::ASCII_GLYPHS;
use ::cli_support::ServeEnv;
use ::shared::test_support::TempDir;
use ::store::location::DEFAULT_INDEX_DIR;
use ::store::location::is_initialized;
use std::io::Cursor;
use std::path::{Path, PathBuf};

/// Runs `command` with `args` in `cwd` under `env`, returning its status and both streams as text.
fn maintenance(command: &str, args: &[&str], cwd: &Path, env: &ServeEnv) -> (i32, String, String) {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let status = index_maintenance_command(command, &args, cwd, env, &ASCII_GLYPHS, false, &mut Cursor::new(""), &mut out, &mut err);
    (status, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn rit_recovery_cli_index_refuses_the_native_home_when_no_home_is_injected() {
    let tmp = TempDir::new("cli-maintenance-native-home");
    let native = PathBuf::from(std::env::var_os("HOME").expect("the test account has a home folder"));
    // Abort before dispatch if home holds an index, so a broken refusal cannot rebuild real account data.
    assert!(!is_initialized(&native), "the test account's home holds an index; this test does not run against it");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let status = index_maintenance_command("index", &[native.to_string_lossy().into_owned()], &tmp.path,
        &ServeEnv::default(), &ASCII_GLYPHS, false, &mut Cursor::new(""), &mut out, &mut err);
    let err = String::from_utf8(err).unwrap();
    assert_eq!(status, 1, "{err}");
    assert!(err.contains("Refusing to index") && err.contains("your home directory"), "{err}");
    // An injected home replaces the account's: it is refused. The account's home may be an ancestor of the injected
    // one (TMPDIR lies under it), so it is not probed here; a sibling folder outside the injected home is ordinary.
    let injected = tmp.join("home");
    std::fs::create_dir_all(&injected).unwrap();
    let env = ServeEnv { home: Some(injected.clone()), ..ServeEnv::default() };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let status = index_maintenance_command("index", &[injected.to_string_lossy().into_owned()], &tmp.path,
        &env, &ASCII_GLYPHS, false, &mut Cursor::new(""), &mut out, &mut err);
    assert_eq!(status, 1);
    assert!(String::from_utf8(err).unwrap().contains("your home directory"));
    let ordinary = tmp.join("ordinary");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    index_maintenance_command("index", &[ordinary.to_string_lossy().into_owned()], &tmp.path,
        &env, &ASCII_GLYPHS, false, &mut Cursor::new(""), &mut out, &mut err);
    let err = String::from_utf8(err).unwrap();
    assert!(!err.contains("Refusing"), "{err}");
    assert!(err.contains("not initialized in"), "{err}");
}

#[test]
fn parser_and_help_run_before_admission_or_any_write() {
    let tmp = TempDir::new("cli-maintenance-parse");
    assert_eq!(index_maintenance_command("status", &["--help".into()], &tmp.path, &ServeEnv::default(), &ASCII_GLYPHS, false,
        &mut Cursor::new(""), &mut Vec::new(), &mut Vec::new()), 1);
    for (args, expected) in [(vec!["--help".into()], 0), (vec!["--quiet".into()], 1)] {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let status = index_maintenance_command("init", &args, &tmp.path, &ServeEnv::default(), &ASCII_GLYPHS, false,
            &mut Cursor::new(""), &mut out, &mut err);
        assert_eq!(status, expected);
        assert_eq!(err.is_empty(), expected == 0);
        assert!(!tmp.join(DEFAULT_INDEX_DIR).exists());
    }
}

#[test]
fn an_unknown_command_and_help_write_exact_text_to_their_own_stream() {
    let tmp = TempDir::new("cli-maintenance-streams");
    assert_eq!(maintenance("status", &[], &tmp.path, &ServeEnv::default()),
        (1, String::new(), "error: unknown command 'status'\n".to_string()));
    assert_eq!(maintenance("init", &["--help"], &tmp.path, &ServeEnv::default()),
        (0, super::index_command_help::index_command_help("init"), String::new()));
}

#[test]
fn rit_a_help_flag_after_the_end_marker_is_a_path_not_a_help_request() {
    let tmp = TempDir::new("cli-maintenance-marker");
    let (status, out, err) = maintenance("sync", &["--", "--help"], &tmp.path, &ServeEnv::default());
    assert_eq!(status, 1, "{err}");
    assert!(out.is_empty(), "{out}");
    assert!(err.contains("not initialized in") && err.contains("--help"), "{err}");
}

#[test]
fn rit_a_failed_command_names_itself_and_a_quiet_sync_stays_silent() {
    let tmp = TempDir::new("cli-maintenance-failure");
    let home = TempDir::new("cli-maintenance-failure-home");
    initialized(&tmp);
    // A relative state dir is refused only after the project is confirmed initialized, before any request.
    let broken = ServeEnv { home: Some(home.path.clone()), state_dir: Some("relative".into()), ..ServeEnv::default() };
    let (status, _, err) = maintenance("index", &[], &tmp.path, &broken);
    assert_eq!(status, 1);
    assert!(err.starts_with("[ERR] Failed to index: CCTING_STATE_DIR must be an absolute path"), "{err}");
    assert_eq!(maintenance("sync", &["-q"], &tmp.path, &broken), (1, String::new(), String::new()));
    let (status, _, err) = maintenance("sync", &[], &tmp.path, &broken);
    assert_eq!(status, 1);
    assert!(err.starts_with("[ERR] Failed to sync: "), "{err}");
}

#[test]
fn rit_an_init_state_dir_refusal_prints_the_clack_error_line_on_the_rail() {
    let tmp = TempDir::new("cli-maintenance-init-failure");
    let home = TempDir::new("cli-maintenance-init-failure-home");
    let env = ServeEnv { home: Some(home.path.clone()), state_dir: Some("relative".into()), ..ServeEnv::default() };
    let (status, out, err) = maintenance("init", &["-y"], &tmp.path, &env);
    assert_eq!(status, 1, "stdout: {out}; stderr: {err}");
    assert!(out.contains("\n|\nx  Failed: "), "stdout: {out}; stderr: {err}");
    assert!(out.contains("CCTING_STATE_DIR must be an absolute path"), "stdout: {out}; stderr: {err}");
}

mod integration {
    #[test]
    fn the_binary_entry_routes_maintenance_arguments_to_the_same_parsers() {
        let run = |args| ::cli::run(std::sync::Arc::new(::source_files::DiskFileSource), args);
        assert_eq!(run(vec!["uninit".into(), "--help".into()]), 0);
        assert_eq!(run(vec!["init".into(), "-q".into()]), 1);
        assert_eq!(run(vec!["bogus".into()]), 1);
    }
}
