// codechi:test rit
use std::cell::RefCell;

use super::rebind_reopen::rebind_reopen;
use super::synthesis_marks::SynthesisMarks;
use ::store::{StopOutcome, StoreError};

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

fn run(
    log: &RefCell<Vec<String>>,
    reopened: Option<&[&str]>,
    stopped: bool,
    marks: &LoggedMarks,
    pending: &mut bool,
) -> Result<(), StoreError> {
    let resurrect = || {
        log.borrow_mut().push("resurrect".to_string());
        match reopened {
            Some(names) => Ok(StopOutcome {
                value: names.iter().map(|name| name.to_string()).collect(),
                stopped,
            }),
            None => Err(StoreError::NoIndex { path: "resurrect-failure".into() }),
        }
    };
    let requeue = || {
        log.borrow_mut().push("requeue".to_string());
        Ok(())
    };
    rebind_reopen(resurrect, marks, pending, requeue)
}

#[test]
fn each_reopened_file_is_checked_and_the_one_synthesis_read_marks_it() {
    let log = RefCell::new(Vec::new());
    let marks = LoggedMarks { log: &log, opening: vec!["b.swift"], failing: None };
    let mut pending = false;
    run(&log, Some(&["a.swift", "b.swift"]), false, &marks, &mut pending).unwrap();
    assert_eq!(*log.borrow(), vec!["resurrect", "opens a.swift", "opens b.swift", "mark", "requeue"]);
    assert!(pending);
}

#[test]
fn stopped_resurrect_checks_planned_files_and_skips_requeue() {
    let log = RefCell::new(Vec::new());
    let marks = LoggedMarks { log: &log, opening: vec!["b.swift"], failing: None };
    let mut pending = false;
    run(&log, Some(&["a.swift", "b.swift"]), true, &marks, &mut pending).unwrap();
    assert_eq!(*log.borrow(), vec!["resurrect", "opens a.swift", "opens b.swift", "mark"]);
    assert!(pending);
}

#[test]
fn one_reopened_file_that_opens_synthesis_is_marked_before_the_requeue() {
    let log = RefCell::new(Vec::new());
    let marks = LoggedMarks { log: &log, opening: vec!["a.swift"], failing: None };
    let mut pending = false;
    run(&log, Some(&["a.swift"]), false, &marks, &mut pending).unwrap();
    assert_eq!(*log.borrow(), vec!["resurrect", "opens a.swift", "mark", "requeue"]);
    assert!(pending);
}

#[test]
fn nothing_reopened_asks_nothing_and_still_requeues() {
    let log = RefCell::new(Vec::new());
    let marks = LoggedMarks { log: &log, opening: vec!["a.swift"], failing: None };
    let mut pending = false;
    run(&log, Some(&[]), false, &marks, &mut pending).unwrap();
    assert_eq!(*log.borrow(), vec!["resurrect", "requeue"]);
    assert!(!pending);
}

#[test]
fn already_pending_reopens_without_asking() {
    let log = RefCell::new(Vec::new());
    let marks = LoggedMarks { log: &log, opening: vec!["a.swift", "b.swift"], failing: None };
    let mut pending = true;
    run(&log, Some(&["a.swift", "b.swift"]), false, &marks, &mut pending).unwrap();
    assert_eq!(*log.borrow(), vec!["resurrect", "requeue"]);
    assert!(pending);
}

#[test]
fn opens_error_is_returned_before_the_requeue() {
    let log = RefCell::new(Vec::new());
    let marks = LoggedMarks { log: &log, opening: vec!["a.swift"], failing: Some("a.swift") };
    let mut pending = false;
    let err = run(&log, Some(&["a.swift", "b.swift"]), false, &marks, &mut pending).unwrap_err();
    assert_eq!(err.to_string(), "no index at opens-failure");
    assert_eq!(*log.borrow(), vec!["resurrect", "opens a.swift"]);
    assert!(!pending);
}

#[test]
fn resurrect_error_is_returned_and_nothing_else_runs() {
    let log = RefCell::new(Vec::new());
    let marks = LoggedMarks { log: &log, opening: vec!["a.swift"], failing: None };
    let mut pending = false;
    let err = run(&log, None, false, &marks, &mut pending).unwrap_err();
    assert_eq!(err.to_string(), "no index at resurrect-failure");
    assert_eq!(*log.borrow(), vec!["resurrect"]);
    assert!(!pending);
}
