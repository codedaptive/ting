// codechi:test zit
use super::{project_idle_timeout, PROJECT_IDLE_ENV};
use std::time::Duration;

#[test]
fn ten_minutes_unless_the_variable_says_otherwise_and_zero_is_never() {
    assert_eq!(PROJECT_IDLE_ENV, "CCTING_PROJECT_IDLE_TIMEOUT_MS");
    let ten = Some(Duration::from_secs(600));
    assert_eq!(project_idle_timeout(None), ten);
    assert_eq!(project_idle_timeout(Some("")), ten);
    assert_eq!(project_idle_timeout(Some("abc")), ten);
    assert_eq!(project_idle_timeout(Some("-5")), ten);
    assert_eq!(
        project_idle_timeout(Some("250.7")),
        Some(Duration::from_millis(250))
    );
    assert_eq!(project_idle_timeout(Some("0")), None);
}
