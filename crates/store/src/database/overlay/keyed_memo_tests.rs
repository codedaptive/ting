use super::keyed_memo::KeyedMemo;
use crate::StoreError;

#[test]
fn hits_reuse_values_and_misses_rebuild() {
    let memo = KeyedMemo::new();
    let mut builds = 0;
    for (key, expected) in [((vec![1], 1), 1), ((vec![2], 1), 2), ((vec![1], 2), 3)] {
        memo.get_or_build(key.clone(), || {
            builds += 1;
            Ok(builds)
        }).unwrap();
        assert_eq!(memo.get_or_build(key, || panic!("unexpected rebuild")).unwrap(), expected);
    }
}

#[test]
fn failed_builds_are_retried() {
    let memo = KeyedMemo::new();
    let key = (vec![1], 2);
    assert!(matches!(memo.get_or_build(key.clone(), || Err(StoreError::ReadOnly)), Err(StoreError::ReadOnly)));
    assert_eq!(memo.get_or_build(key, || Ok(7)).unwrap(), 7);
}

#[test]
fn older_build_finishing_last_preserves_newer_value() {
    for older in [(vec![4], 1), (vec![1], 2)] {
        let memo = KeyedMemo::new();
        let newer = (vec![2], 2);
        let result = memo.get_or_build(older, || {
            memo.get_or_build(newer.clone(), || Ok(8))?;
            Ok(3)
        });
        assert_eq!(result.unwrap(), 3);
        assert_eq!(memo.get_or_build(newer, || panic!("newer value lost")).unwrap(), 8);
    }
}
