// codechi:test zut
use super::command_state_dir;
use std::path::PathBuf;

const IGNORED: &str = "CCTING_NO_DAEMON is ignored: this command answers through the Ting server.\n";

#[test]
fn zut_command_state_dir_says_no_daemon_is_ignored_and_names_a_bad_state_dir() {
    // (CCTING_NO_DAEMON, CCTING_STATE_DIR, XDG_STATE_HOME, HOME, stderr, Ok path, or text the Err contains)
    let rows: [(Option<&str>, Option<&str>, Option<&str>, Option<&str>, &str, Result<&str, &str>); 8] = [
        (None, Some("/nx-ccting/state"), None, Some("/h"), "", Ok("/nx-ccting/state")),
        (Some("1"), Some("/nx-ccting/state"), None, Some("/h"), IGNORED, Ok("/nx-ccting/state")),
        (Some("0"), Some("/nx-ccting/state"), None, Some("/h"), IGNORED, Ok("/nx-ccting/state")),
        (Some(""), Some("/nx-ccting/state"), None, Some("/h"), IGNORED, Ok("/nx-ccting/state")),
        (None, Some("rel/state"), None, Some("/h"), "", Err("(it is \"rel/state\")")),
        (Some("1"), Some("rel/state"), None, Some("/h"), IGNORED, Err("(it is \"rel/state\")")),
        (None, None, Some("/nx-ccting-xdg"), None, "", Ok("/nx-ccting-xdg/ccting")),
        (None, None, None, Some(""), "", Err("set CCTING_STATE_DIR")),
    ];
    for (no_daemon, state, xdg, home, stderr, expected) in rows {
        let row = format!("{no_daemon:?} {state:?} {xdg:?} {home:?}");
        let env = |name: &str| -> Option<String> {
            match name {
                "CCTING_NO_DAEMON" => no_daemon,
                "CCTING_STATE_DIR" => state,
                "XDG_STATE_HOME" => xdg,
                "HOME" => home,
                _ => None,
            }
            .map(String::from)
        };
        let mut err = Vec::new();
        let got = command_state_dir(&env, &mut err);
        assert_eq!(String::from_utf8(err).unwrap(), stderr, "{row}");
        match expected {
            Ok(path) => assert_eq!(got, Ok(PathBuf::from(path)), "{row}"),
            Err(part) => assert!(got.as_ref().is_err_and(|why| why.contains(part)), "{row}: {got:?}"),
        }
    }
}
