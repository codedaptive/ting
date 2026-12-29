use std::time::UNIX_EPOCH;

use super::{memoized_framework_names, FrameworkMemo};
use crate::index::MarkerStamp;

#[test]
fn reuses_names_only_for_matching_files_and_markers() {
    let markers = |size| {
        vec![
            ("z.swift".to_string(), MarkerStamp::Stat(Some((UNIX_EPOCH, size)))),
            ("a.json".to_string(), MarkerStamp::Stat(None)),
        ]
    };
    let cached = FrameworkMemo {
        files_key: 7,
        names: vec!["swiftui".to_string()],
        markers: markers(10),
    };
    for (row, mut memo, key, size, restats, detects, expected) in [
        ("empty", None, 7, 11, 0, 1, "vapor"),
        ("unchanged", Some(cached.clone()), 7, 10, 1, 0, "swiftui"),
        ("size changed", Some(cached.clone()), 7, 11, 1, 1, "vapor"),
        ("key changed", Some(cached), 8, 11, 0, 1, "vapor"),
    ] {
        let mut calls = (0, 0);
        let names = memoized_framework_names(
            &mut memo,
            key,
            |paths| {
                calls.0 += 1;
                assert_eq!(paths, ["z.swift", "a.json"], "{row}");
                markers(size)
            },
            || {
                calls.1 += 1;
                Some((vec!["vapor".to_string()], markers(11)))
            },
        );
        assert_eq!(calls, (restats, detects), "{row}");
        assert_eq!(names, Some(vec![expected.to_string()]), "{row}");
        assert_eq!(memo, Some(FrameworkMemo {
            files_key: key,
            names: vec![expected.to_string()],
            markers: markers(size),
        }), "{row}");
    }
}

#[test]
fn unread_detection_is_not_memoized() {
    let mut memo = None;
    let result = memoized_framework_names(&mut memo, 7, |_| unreachable!(), || None);
    assert_eq!(result, None);
    assert_eq!(memo, None);
    let result = memoized_framework_names(&mut memo, 7, |_| unreachable!(), || {
        Some((vec!["vapor".to_string()], Vec::new()))
    });
    assert_eq!(result, Some(vec!["vapor".to_string()]));
}
