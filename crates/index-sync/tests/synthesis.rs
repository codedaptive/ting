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
