use super::keyed_memo::KeyedMemo;
use crate::StoreError;

#[test]
fn hits_reuse_values_and_misses_rebuild() {
    let memo = KeyedMemo::new();
    let mut builds = 0;
    for (key, expected) in [((Some(1), 1), 1), ((Some(2), 1), 2), ((Some(1), 2), 3)] {
        memo.get_or_build(key, || {
            builds += 1;
            Ok(builds)
        }).unwrap();
        assert_eq!(memo.get_or_build(key, || panic!("unexpected rebuild")).unwrap(), expected);
    }
}

#[test]
fn failed_builds_are_retried() {
    let memo = KeyedMemo::new();
    let key = (Some(1), 2);
    assert!(matches!(memo.get_or_build(key, || Err(StoreError::ReadOnly)), Err(StoreError::ReadOnly)));
    assert_eq!(memo.get_or_build(key, || Ok(7)).unwrap(), 7);
}

#[test]
fn older_build_finishing_last_preserves_newer_value() {
    for older in [(Some(4), 1), (Some(1), 2)] {
        let memo = KeyedMemo::new();
        let newer = (Some(2), 2);
        let result = memo.get_or_build(older, || {
            memo.get_or_build(newer, || Ok(8))?;
            Ok(3)
        });
        assert_eq!(result.unwrap(), 3);
        assert_eq!(memo.get_or_build(newer, || panic!("newer value lost")).unwrap(), 8);
    }
}
