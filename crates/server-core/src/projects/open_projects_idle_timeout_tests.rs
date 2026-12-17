// codechi:test zit
use super::test_opener::{counting_opener, Counts};
use super::OpenProjects;
use std::sync::Arc;
use std::time::Duration;

#[test]
fn reports_the_timeout_it_was_made_with() {
    let opener = || counting_opener(Arc::new(Counts::default()));
    let idle = Some(Duration::from_millis(7));
    assert_eq!(OpenProjects::new(opener(), idle).idle_timeout(), idle);
    assert_eq!(OpenProjects::new(opener(), None).idle_timeout(), None);
}
