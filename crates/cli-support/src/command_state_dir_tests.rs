use super::command_state_dir;
use std::path::{Path, PathBuf};

const IGNORED: &str = "CCTING_NO_DAEMON is ignored: this command answers through the Ting server.\n";

#[test]
fn zut_command_state_dir_says_no_daemon_is_ignored_and_names_a_bad_state_dir() {
    let home = Some(Path::new("/h"));
    let rows: [(Option<&str>, Option<&str>, Option<&str>, Option<&Path>, &str, Result<&str, &str>); 8] = [
        (None, Some("/nx-ccting/state"), None, home, "", Ok("/nx-ccting/state")),
        (Some("1"), Some("/nx-ccting/state"), None, home, IGNORED, Ok("/nx-ccting/state")),
        (Some("0"), Some("/nx-ccting/state"), None, home, IGNORED, Ok("/nx-ccting/state")),
        (Some(""), Some("/nx-ccting/state"), None, home, IGNORED, Ok("/nx-ccting/state")),
        (None, Some("rel/state"), None, home, "", Err("(it is \"rel/state\")")),
        (Some("1"), Some("rel/state"), None, home, IGNORED, Err("(it is \"rel/state\")")),
        (None, None, Some("/nx-ccting-xdg"), None, "", Ok("/nx-ccting-xdg/ccting")),
        (None, None, None, None, "", Err("set CCTING_STATE_DIR")),
    ];
    for (no_daemon, state, xdg, home, stderr, expected) in rows {
        let row = format!("{no_daemon:?} {state:?} {xdg:?} {home:?}");
        let env = |name: &str| -> Option<String> {
            match name {
                "CCTING_NO_DAEMON" => no_daemon,
                "CCTING_STATE_DIR" => state,
                "XDG_STATE_HOME" => xdg,
                _ => None,
            }
            .map(String::from)
        };
        let mut err = Vec::new();
        let got = command_state_dir(&env, home, &mut err);
        assert_eq!(String::from_utf8(err).unwrap(), stderr, "{row}");
        match expected {
            Ok(path) => assert_eq!(got, Ok(PathBuf::from(path)), "{row}"),
            Err(part) => assert!(got.as_ref().is_err_and(|why| why.contains(part)), "{row}: {got:?}"),
        }
    }
}
