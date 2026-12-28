use super::{open_fake_project, OpenProjects};
use std::time::Duration;

#[test]
fn zut_status_read_bound_is_two_seconds_unless_set() {
    let projects = OpenProjects::new(open_fake_project(), None);
    assert_eq!(projects.status_read_bound(), Duration::from_millis(2000));
    let projects = projects.with_status_read_bound(Duration::from_millis(150));
    assert_eq!(projects.status_read_bound(), Duration::from_millis(150));
}
