// codechi:test zit
use super::{ServeEnv, ServeMode};

#[test]
fn the_default_is_the_proxy_with_nothing_set() {
    let env = ServeEnv::default();
    assert_eq!(env.mode, ServeMode::Proxy);
    assert_eq!(env.no_daemon, None);
    assert!(env.tools.is_none() && env.state_dir.is_none() && env.home.is_none());
}
