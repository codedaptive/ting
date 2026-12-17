// codechi:test zut
//! Home lookup is read-only and uses a nonempty HOME on unix. Windows' USERPROFILE order is
//! std's home_dir; no test covers it yet.
#![cfg(unix)]

use std::path::PathBuf;

use super::real_home::real_home;

#[test]
fn nonempty_home_environment_takes_precedence() {
    if let Some(home) = std::env::var_os("HOME").filter(|home| !home.is_empty()) {
        assert_eq!(real_home(), Some(PathBuf::from(home)));
    }
}
