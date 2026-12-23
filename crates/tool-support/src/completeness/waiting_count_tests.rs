// codechi:test zut
use super::waiting_count;
use ::store::{IndexCompletion::*, StoreError};

#[test]
fn waiting_count_gates_the_pending_read() {
    for (case, completion, pending, expected) in [
        ("complete", Ok(Complete), Ok(7), (0, false)),
        ("unreadable", Err(StoreError::ReadOnly), Ok(7), (0, false)),
        ("unfinished", Ok(Incomplete), Ok(2), (2, true)),
        ("unrecorded", Ok(Unrecorded), Ok(5), (5, true)),
        ("count failed", Ok(Incomplete), Err(StoreError::ReadOnly), (0, true)),
        ("unrecorded count failed", Ok(Unrecorded), Err(StoreError::ReadOnly), (0, true)),
    ] {
        let mut called = false;
        let waiting = waiting_count(completion, || {
            called = true;
            pending
        });
        assert_eq!((waiting, called), expected, "{case}");
    }
}
