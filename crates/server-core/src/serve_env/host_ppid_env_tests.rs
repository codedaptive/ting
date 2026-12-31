// codechi:test zut
use super::HOST_PPID_ENV;

#[test]
fn names_the_forks_variable() {
    assert_eq!(HOST_PPID_ENV, "CCTING_HOST_PPID");
}
