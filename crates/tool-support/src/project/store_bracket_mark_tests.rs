// codechi:test zut
use super::store_bracket_mark::StoreBracketMark;

#[test]
fn store_bracket_mark_set_and_nested_scopes_restore_the_previous_owner() {
    let first = 1_u8;
    let second = 2_u8;
    assert!(!StoreBracketMark::is_open(&first));
    {
        let _outer = StoreBracketMark::set(&first);
        assert!(StoreBracketMark::is_open(&first));
        assert!(!StoreBracketMark::is_open(&second));
        {
            let _inner = StoreBracketMark::set(&second);
            assert!(!StoreBracketMark::is_open(&first));
            assert!(StoreBracketMark::is_open(&second));
        }
        assert!(StoreBracketMark::is_open(&first));
        assert!(!StoreBracketMark::is_open(&second));
    }
    assert!(!StoreBracketMark::is_open(&first));
    assert!(!StoreBracketMark::is_open(&second));
}

#[test]
fn store_bracket_mark_is_cleared_on_panic() {
    let owner = 1_u8;
    let marked = std::cell::Cell::new(false);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _mark = StoreBracketMark::set(&owner);
        marked.set(StoreBracketMark::is_open(&owner));
        panic!("unwind the guard");
    }));
    assert!(result.is_err());
    assert!(marked.get());
    assert!(!StoreBracketMark::is_open(&owner));
}

#[test]
fn store_bracket_mark_is_local_to_its_thread() {
    let owner = 1_u8;
    let _mark = StoreBracketMark::set(&owner);
    std::thread::scope(|scope| {
        scope.spawn(|| assert!(!StoreBracketMark::is_open(&owner))).join().unwrap();
    });
    assert!(StoreBracketMark::is_open(&owner));
}
