// codechi:test rit
//! `ExactNameMemo::package_objects` runs its scan once.

use std::cell::Cell;
use std::collections::HashMap;

use super::exact_name_memo::ExactNameMemo;

#[test]
fn scans_once_and_answers_the_first_scan_after() {
    let memo = ExactNameMemo::default();
    let scans = Cell::new(0);
    let scan = |name: &str| {
        scans.set(scans.get() + 1);
        HashMap::from([(name.to_owned(), vec!["Api".to_owned()])])
    };
    assert!(memo.package_objects(|| scan("first")).contains_key("first"));
    let again = memo.package_objects(|| scan("second"));
    assert!(again.contains_key("first") && !again.contains_key("second"));
    assert_eq!(scans.get(), 1);
}
