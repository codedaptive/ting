// codechi:test zut
use super::test_opener::{counting_opener, stamped_projects, Counts};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[test]
fn opened_status_since_requires_a_recent_open_not_a_current_stamp() {
    let counts = Arc::new(Counts::default());
    let stamp = Arc::new(Mutex::new("first".to_string()));
    let projects = stamped_projects(counts.clone(), Arc::default(), stamp.clone());
    let held = Path::new("/held");
    let before = Instant::now();
    assert!(!projects.opened_status_since(held, None, before), "not open");
    projects.open_status_with(held, None, || ((), Some(counting_opener(counts)(held).unwrap())));
    let after = Instant::now() + Duration::from_nanos(1);
    assert!(projects.opened_status_since(held, None, before), "opened during the call");
    assert!(!projects.opened_status_since(held, Some(".other"), before), "another folder");
    assert!(!projects.opened_status_since(held, None, after), "opened before the call");
    *stamp.lock().unwrap() = "second".to_string();
    assert!(projects.opened_status_since(held, None, before), "stamp only gates reuse");
}
