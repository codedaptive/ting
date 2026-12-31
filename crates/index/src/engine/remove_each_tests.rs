// codechi:test rit
use std::cell::RefCell;

use super::remove_each::remove_each;
use super::synthesis_marks::SynthesisMarks;
use ::store::StoreError;

/// Writes `opens <path>` and `mark` into the shared `log`; `opens` answers true for the paths in `opening` and
/// fails for `failing`.
struct LoggedMarks<'a> {
    log: &'a RefCell<Vec<String>>,
    opening: Vec<&'static str>,
    failing: Option<&'static str>,
}

impl SynthesisMarks for LoggedMarks<'_> {
    fn opens(&self, path: &str, _content: Option<&str>) -> Result<bool, StoreError> {
        self.log.borrow_mut().push(format!("opens {path}"));
        if self.failing == Some(path) {
            return Err(StoreError::NoIndex { path: "opens-failure".into() });
        }
        Ok(self.opening.contains(&path))
    }

    fn mark(&self) -> Result<(), StoreError> {
        self.log.borrow_mut().push("mark".to_string());
        Ok(())
    }
}

fn paths(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

fn run(
    log: &RefCell<Vec<String>>,
    names: &[&str],
    cancelled: bool,
    marks: &LoggedMarks,
    pending: &mut bool,
) -> Result<(), StoreError> {
    remove_each(&paths(names), 0, || cancelled, marks, pending, |batch| {
        log.borrow_mut().push(format!("remove {}", batch.join(" ")));
        Ok(())
    })
}

#[test]
fn checks_every_path_before_removing_a_batch_and_stops_between_batches() {
    let log = RefCell::new(Vec::new());
    let marks = LoggedMarks { log: &log, opening: vec!["b"], failing: None };
    let cancelled = std::cell::Cell::new(false);
    let mut pending = false;
    remove_each(&paths(&["a", "b", "c"]), 2, || cancelled.get(), &marks, &mut pending, |batch| {
        log.borrow_mut().push(format!("remove {}", batch.join(" ")));
        cancelled.set(true);
        Ok(())
    }).unwrap();
    assert_eq!(*log.borrow(), ["opens a", "opens b", "mark", "remove a b"]);
    assert!(pending);
}

#[test]
fn removed_file_that_opens_synthesis_is_marked_before_its_remove() {
    let log = RefCell::new(Vec::new());
    let marks = LoggedMarks { log: &log, opening: vec!["a.swift"], failing: None };
    let mut pending = false;
    run(&log, &["a.swift"], false, &marks, &mut pending).unwrap();
    assert_eq!(*log.borrow(), vec!["opens a.swift", "mark", "remove a.swift"]);
    assert!(pending);
}

#[test]
fn only_the_second_file_opens_synthesis() {
    let log = RefCell::new(Vec::new());
    let marks = LoggedMarks { log: &log, opening: vec!["b"], failing: None };
    let mut pending = false;
    run(&log, &["a", "b"], false, &marks, &mut pending).unwrap();
    assert_eq!(*log.borrow(), vec!["opens a", "remove a", "opens b", "mark", "remove b"]);
    assert!(pending);
}

#[test]
fn already_pending_removes_without_asking() {
    let log = RefCell::new(Vec::new());
    let marks = LoggedMarks { log: &log, opening: vec!["a", "b"], failing: None };
    let mut pending = true;
    run(&log, &["a", "b"], false, &marks, &mut pending).unwrap();
    assert_eq!(*log.borrow(), vec!["remove a", "remove b"]);
    assert!(pending);
}

#[test]
fn opens_error_is_returned_before_that_file_is_removed() {
    let log = RefCell::new(Vec::new());
    let marks = LoggedMarks { log: &log, opening: vec!["a"], failing: Some("a") };
    let mut pending = false;
    let err = run(&log, &["a"], false, &marks, &mut pending).unwrap_err();
    assert_eq!(err.to_string(), "no index at opens-failure");
    assert_eq!(*log.borrow(), vec!["opens a"]);
    assert!(!pending);
}

#[test]
fn cancelled_run_asks_and_removes_nothing() {
    let log = RefCell::new(Vec::new());
    let marks = LoggedMarks { log: &log, opening: vec!["a"], failing: None };
    let mut pending = false;
    run(&log, &["a"], true, &marks, &mut pending).unwrap();
    assert!(log.borrow().is_empty());
    assert!(!pending);
}
