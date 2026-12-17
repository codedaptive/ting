// codechi:test zut
use super::DAEMON_INTERNAL_ENV;

#[test]
fn names_the_forks_variable() {
    assert_eq!(DAEMON_INTERNAL_ENV, "CCTING_DAEMON_INTERNAL");
}
