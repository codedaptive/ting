use index_sync::open_synthesis;
use store::StoreError;

#[test]
fn synthesis_becomes_pending_only_after_a_successful_mark() {
    // Existing state, change needs synthesis, failed step, expected calls and final state.
    for (mut pending, needed, fail, calls, expected) in [
        (true, true, None, (0, 0), true),
        (false, false, None, (1, 0), false),
        (false, true, None, (1, 1), true),
        (false, true, Some("check"), (1, 0), false),
        (false, true, Some("mark"), (1, 1), false),
    ] {
        let (mut checks, mut marks) = (0, 0);
        let step = |name: &str| {
            if fail == Some(name) {
                Err(StoreError::NoIndex { path: name.into() })
            } else {
                Ok(())
            }
        };
        let result = open_synthesis(
            &mut pending,
            || {
                checks += 1;
                step("check")?;
                Ok(needed)
            },
            || {
                marks += 1;
                step("mark")
            },
        );
        assert_eq!((checks, marks), calls, "failed step {fail:?}");
        assert_eq!(pending, expected, "failed step {fail:?}");
        match fail {
            None => result.unwrap(),
            Some(name) => {
                assert!(matches!(result, Err(StoreError::NoIndex { path }) if path == std::path::Path::new(name)))
            }
        }
    }
}

#[test]
fn file_changes_reach_the_marker_once() {
    use index_sync::{check_synthesis, SynthesisMarks};
    use std::cell::Cell;
    struct Marks(Cell<usize>);
    impl SynthesisMarks for Marks {
        fn opens(&self, path: &str, content: Option<&str>) -> Result<bool, StoreError> {
            assert_eq!(path, "a.rs");
            self.0.set(self.0.get() + 1);
            Ok(content == Some("changed"))
        }
        fn mark(&self) -> Result<(), StoreError> {
            self.0.set(self.0.get() + 10);
            Ok(())
        }
    }
    let marks = Marks(Cell::new(0));
    let mut pending = false;
    check_synthesis(&marks, &mut pending, "a.rs", None).unwrap();
    assert!(!pending);
    assert_eq!(marks.0.get(), 1);
    check_synthesis(&marks, &mut pending, "a.rs", Some("changed")).unwrap();
    assert!(pending);
    check_synthesis(&marks, &mut pending, "unused", None).unwrap();
    assert_eq!(marks.0.get(), 12);
}
