// codechi:test zit
use ::index::new_index_result;

use super::builder_test_support::idle_shared;

#[test]
fn a_build_is_shared_while_others_wait_and_cleared_by_the_last_taker() {
    for (row, others, returned, kept) in [("others-wait", true, Some(5), true), ("last-taker", false, Some(5), false)] {
        let (shared, _) = idle_shared(&format!("take-build-{row}"));
        let mut state = shared.lock();
        let mut result = new_index_result(0, 0.0);
        result.files_indexed = 5;
        state.builds.insert("job".into(), result);
        if others {
            state.waiters.insert("job".into(), 1);
        }
        assert_eq!(state.take_build("job").map(|result| result.files_indexed), returned, "{row}");
        assert_eq!(state.builds.contains_key("job"), kept, "{row}");
    }
}
