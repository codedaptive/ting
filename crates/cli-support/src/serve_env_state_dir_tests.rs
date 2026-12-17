// codechi:test zit
use super::ServeEnv;
use std::path::PathBuf;

// `command_state_dir_tests` holds the cases of the decision; this one shows serve's values reach it.
#[test]
fn zut_state_dir_for_serve_says_no_daemon_is_ignored_and_takes_the_state_dir_set() {
    let env = ServeEnv {
        no_daemon: Some(String::new()),
        state_dir: Some("/nx-ccting/state".into()),
        home: Some(PathBuf::from("/h")),
        ..ServeEnv::default()
    };
    let mut err = Vec::new();
    let got = env.state_dir_for_serve(&mut err);
    assert_eq!(
        String::from_utf8(err).unwrap(),
        "CCTING_NO_DAEMON is ignored: this command answers through the Ting server.\n"
    );
    assert_eq!(got, Ok(PathBuf::from("/nx-ccting/state")));
}
