// codechi:test zut
use super::ServeMode;

#[test]
fn the_default_is_the_proxy() {
    assert_eq!(ServeMode::default(), ServeMode::Proxy);
}
