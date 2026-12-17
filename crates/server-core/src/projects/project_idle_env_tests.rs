// codechi:test zut
use super::PROJECT_IDLE_ENV;

#[test]
fn names_the_forks_variable() {
    assert_eq!(PROJECT_IDLE_ENV, "CCTING_PROJECT_IDLE_TIMEOUT_MS");
}
