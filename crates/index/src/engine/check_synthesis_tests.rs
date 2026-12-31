// codechi:test rit
use std::cell::{Cell, RefCell};

use super::check_synthesis::check_synthesis;
use super::synthesis_marks::SynthesisMarks;
use ::store::StoreError;

/// Answers `opens` true for the paths in `opening`, recording each `opens` call's path and content and counting
/// `mark` calls.
struct FakeMarks {
    opening: Vec<&'static str>,
    opens_calls: RefCell<Vec<(String, Option<String>)>>,
    marks: Cell<usize>,
}

impl FakeMarks {
    fn new(opening: Vec<&'static str>) -> Self {
        FakeMarks { opening, opens_calls: RefCell::new(Vec::new()), marks: Cell::new(0) }
    }
}

impl SynthesisMarks for FakeMarks {
    fn opens(&self, path: &str, content: Option<&str>) -> Result<bool, StoreError> {
        self.opens_calls.borrow_mut().push((path.to_string(), content.map(str::to_string)));
        Ok(self.opening.contains(&path))
    }

    fn mark(&self) -> Result<(), StoreError> {
        self.marks.set(self.marks.get() + 1);
        Ok(())
    }
}

#[test]
fn file_that_opens_synthesis_is_marked_once_and_sets_pending() {
    let marks = FakeMarks::new(vec!["a.swift"]);
    let mut pending = false;
    check_synthesis(&marks, &mut pending, "a.swift", None).unwrap();
    assert_eq!(*marks.opens_calls.borrow(), vec![("a.swift".to_string(), None)]);
    assert_eq!(marks.marks.get(), 1);
    assert!(pending);
}

#[test]
fn file_that_does_not_open_synthesis_is_not_marked() {
    let marks = FakeMarks::new(vec!["a.swift"]);
    let mut pending = false;
    check_synthesis(&marks, &mut pending, "b.swift", None).unwrap();
    assert_eq!(*marks.opens_calls.borrow(), vec![("b.swift".to_string(), None)]);
    assert_eq!(marks.marks.get(), 0);
    assert!(!pending);
}

#[test]
fn already_pending_asks_nothing() {
    let marks = FakeMarks::new(vec!["a.swift"]);
    let mut pending = true;
    check_synthesis(&marks, &mut pending, "a.swift", None).unwrap();
    assert!(marks.opens_calls.borrow().is_empty());
    assert_eq!(marks.marks.get(), 0);
    assert!(pending);
}

#[test]
fn content_is_passed_through_to_opens() {
    let marks = FakeMarks::new(vec![]);
    let mut pending = false;
    check_synthesis(&marks, &mut pending, "b.swift", Some("struct B {}")).unwrap();
    assert_eq!(
        *marks.opens_calls.borrow(),
        vec![("b.swift".to_string(), Some("struct B {}".to_string()))]
    );
}
