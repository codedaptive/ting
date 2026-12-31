use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use super::{with_root_memo, FrameworkMemo};
use crate::index::MarkerStamp;

#[test]
fn with_root_memo_cases() {
    let memo = |files_key| FrameworkMemo {
        files_key,
        names: vec![],
        markers: vec![("a".into(), MarkerStamp::Stat(None)), ("b".into(), MarkerStamp::Stat(None))],
    };
    let root = Path::new("root");
    let other = Path::new("other");
    for (name, initial, limit, replacement, expected_root, expected_other) in [
        ("replace root", Some(1), 6, Some(2), Some(2), Some(3)),
        ("preserve other at limit", None, 4, Some(2), Some(2), Some(3)),
        ("unlocked during run", Some(1), 4, Some(1), Some(1), Some(3)),
        ("clear past marker limit", None, 3, Some(2), Some(2), None),
        ("leave root absent", Some(1), 4, None, None, Some(3)),
    ] {
        let mut map = HashMap::from([(PathBuf::from(other), memo(3))]);
        if let Some(key) = initial {
            map.insert(root.to_owned(), memo(key));
        }
        let memos = Mutex::new(map);
        let seen = with_root_memo(&memos, root, limit, |entry: &mut Option<FrameworkMemo>| {
            assert!(memos.try_lock().is_ok(), "{name}");
            std::mem::replace(entry, replacement.map(memo))
        });
        assert_eq!(seen, initial.map(memo), "{name}");
        let stored = memos.into_inner().unwrap();
        assert_eq!(stored.get(root), expected_root.map(memo).as_ref(), "{name}");
        assert_eq!(stored.get(other), expected_other.map(memo).as_ref(), "{name}");
    }
}
