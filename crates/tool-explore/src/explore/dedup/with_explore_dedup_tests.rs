// codechi:test zut
use std::ffi::{OsStr, OsString};
use std::panic::{catch_unwind, AssertUnwindSafe};

use super::with_explore_dedup::EXPLORE_DEDUP_OVERRIDE;
use super::*;

fn current() -> Option<Option<OsString>> {
    EXPLORE_DEDUP_OVERRIDE.with(|cell| cell.borrow().clone())
}

/// Runs `inner` as a nested setting under `outer` (None: no enclosing call), returning whether the body ran with
/// `inner`, the body's result, and the setting found after the nested call ended.
fn nested(
    outer: Option<Option<&str>>,
    inner: Option<&str>,
    panics: bool,
) -> (bool, Option<u8>, Option<Option<OsString>>) {
    let run = || {
        let mut seen = false;
        let result = catch_unwind(AssertUnwindSafe(|| {
            with_explore_dedup(inner.map(OsStr::new), || {
                seen = current() == Some(inner.map(OsString::from));
                if panics {
                    panic!("body panics");
                }
                7u8
            })
        }))
        .ok();
        (seen, result, current())
    };
    match outer {
        Some(value) => with_explore_dedup(value.map(OsStr::new), run),
        None => run(),
    }
}

#[test]
fn the_setting_holds_for_the_body_and_the_previous_one_returns_after_it() {
    // (enclosing setting, nested setting, body panics, result, setting after the nested call)
    let rows: [(
        Option<Option<&str>>,
        Option<&str>,
        bool,
        Option<u8>,
        Option<Option<&str>>,
    ); 5] = [
        (None, Some("1"), false, Some(7), None),
        (None, None, true, None, None),
        (Some(Some("1")), None, false, Some(7), Some(Some("1"))),
        (Some(Some("1")), Some("0"), true, None, Some(Some("1"))),
        (Some(None), Some("on"), false, Some(7), Some(None)),
    ];
    for (outer, inner, panics, result, after) in rows {
        let row = format!("{outer:?} {inner:?} panics={panics}");
        let (seen, got, restored) = nested(outer, inner, panics);
        assert!(seen, "{row}: the body did not see its setting");
        assert_eq!(got, result, "{row}");
        assert_eq!(
            restored,
            after.map(|value| value.map(OsString::from)),
            "{row}"
        );
    }
    assert_eq!(current(), None, "the test thread kept a setting");
}
