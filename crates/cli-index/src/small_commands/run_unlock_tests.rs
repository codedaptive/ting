// codechi:test rit
use super::lock_repair::LockRepair;
use super::run_unlock::run_unlock;
use super::unlock_deps::UnlockDeps;
use ::cli_support::{Glyphs, ANSI_COLORS, ASCII_GLYPHS};
use shared::PROGRAM_NAME;
use std::cell::RefCell;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

fn run(args: &[&str], glyphs: &Glyphs, deps: &UnlockDeps<'_>) -> (i32, String, String) {
    let args = args.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run_unlock(&args, Path::new("/cwd"), glyphs, &mut out, &mut err, deps);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

fn none(_: &Path) -> io::Result<LockRepair> {
    Ok(LockRepair::None { lock_path: "/project/.ccting/ccting.lock".into() })
}

#[test]
fn zut_help_precedes_other_options_and_never_resolves() {
    let deps = UnlockDeps { resolve: &|_, _| panic!("resolve"), initialized: &|_| panic!("initialized"), repair: &|_| panic!("repair") };
    for args in [&["-h"][..], &["--bad", "--help"][..]] {
        assert_eq!(run(args, &ASCII_GLYPHS, &deps), (0, format!("Usage: {PROGRAM_NAME} unlock [options] [path]\n\nRemove a stale lock file that is blocking indexing\n\nOptions:\n  -h, --help  display help for command\n"), String::new()));
    }
}

#[test]
fn zut_unknown_option_reports_first_option() {
    let deps = UnlockDeps { resolve: &|_, _| panic!("resolve"), initialized: &|_| false, repair: &none };
    assert_eq!(run(&["-x", "--bad"], &ASCII_GLYPHS, &deps), (1, String::new(), "error: unknown option '-x'\n".into()));
}

#[test]
fn zut_excess_positionals_count_dash_and_help_after_marker() {
    let deps = UnlockDeps { resolve: &|_, _| panic!("resolve"), initialized: &|_| false, repair: &none };
    assert_eq!(run(&["-", "--", "--help"], &ASCII_GLYPHS, &deps), (1, String::new(), "error: too many arguments for 'unlock'. Expected 1 argument but got 2.\n".into()));
}

#[test]
fn zut_marker_passes_help_as_path_and_resolve_receives_cwd() {
    let seen = RefCell::new(None);
    let deps = UnlockDeps { resolve: &|path, cwd| { *seen.borrow_mut() = Some((path.map(str::to_owned), cwd.to_path_buf())); PathBuf::from("/project") }, initialized: &|_| true, repair: &none };
    assert_eq!(run(&["--", "--help"], &ASCII_GLYPHS, &deps), (0, "[i] No stale lock files found - nothing to do\n".into(), String::new()));
    assert_eq!(*seen.borrow(), Some((Some("--help".into()), PathBuf::from("/cwd"))));
}

#[test]
fn zut_uninitialized_reports_error_but_succeeds_without_repair() {
    let deps = UnlockDeps { resolve: &|_, _| "/project".into(), initialized: &|p| { assert_eq!(p, Path::new("/project")); false }, repair: &|_| panic!("repair") };
    assert_eq!(run(&[], &ASCII_GLYPHS, &deps), (0, String::new(), "[ERR] Ting not initialized in /project\n".into()));
}

#[test]
fn zut_no_lock_reports_nothing_to_do() {
    let deps = UnlockDeps { resolve: &|_, _| "/project".into(), initialized: &|_| true, repair: &none };
    assert_eq!(run(&[], &ASCII_GLYPHS, &deps), (0, "[i] No stale lock files found - nothing to do\n".into(), String::new()));
}

#[test]
fn zut_removed_prints_exact_success_with_plain_and_ansi_glyphs() {
    let deps = UnlockDeps { resolve: &|_, _| "/project".into(), initialized: &|_| true, repair: &|p| { assert_eq!(p, Path::new("/project")); Ok(LockRepair::Removed { lock_path: "/project/lock".into() }) } };
    assert_eq!(run(&[], &ASCII_GLYPHS, &deps), (0, "[OK] Removed stale lock artifacts. You can now run indexing again.\n".into(), String::new()));
    assert_eq!(run(&[], &Glyphs { colors: ANSI_COLORS, ..ASCII_GLYPHS }, &deps), (0, "\x1b[32m[OK]\x1b[0m Removed stale lock artifacts. You can now run indexing again.\n".into(), String::new()));
}

#[test]
fn zut_held_and_contended_report_their_messages() {
    for repair in [LockRepair::Held { lock_path: "/lock".into(), pid: 42, message: "held".into() }, LockRepair::Contended { lock_path: "/lock".into(), message: "contended".into() }] {
        let message = match &repair { LockRepair::Held { message, .. } | LockRepair::Contended { message, .. } => message.clone(), _ => unreachable!() };
        let deps = UnlockDeps { resolve: &|_, _| "/project".into(), initialized: &|_| true, repair: &|_| Ok(repair.clone()) };
        let expected = if message == "held" { "[ERR] held\n" } else { "[ERR] contended\n" };
        assert_eq!(run(&[], &ASCII_GLYPHS, &deps), (1, String::new(), expected.into()));
    }
}

#[test]
fn zut_repair_error_is_reported() {
    let deps = UnlockDeps { resolve: &|_, _| "/project".into(), initialized: &|_| true, repair: &|_| Err(io::Error::other("disk failed")) };
    assert_eq!(run(&[], &ASCII_GLYPHS, &deps), (1, String::new(), "[ERR] Failed to remove lock: disk failed\n".into()));
}

struct Broken;
impl Write for Broken {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> { Err(io::Error::other("broken")) }
    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}

#[test]
fn zut_failed_output_write_returns_failure() {
    let deps = UnlockDeps { resolve: &|_, _| "/project".into(), initialized: &|_| true, repair: &none };
    assert_eq!(run_unlock(&[], Path::new("/cwd"), &ASCII_GLYPHS, &mut Broken, &mut Vec::new(), &deps), 1);
}

#[test]
fn zut_failed_error_write_returns_failure_even_when_uninitialized() {
    let deps = UnlockDeps { resolve: &|_, _| "/project".into(), initialized: &|_| false, repair: &none };
    assert_eq!(run_unlock(&[], Path::new("/cwd"), &ASCII_GLYPHS, &mut Vec::new(), &mut Broken, &deps), 1);
}
