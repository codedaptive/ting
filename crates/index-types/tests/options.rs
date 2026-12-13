use std::sync::atomic::{AtomicBool, Ordering};

use ::extract_base::ExtractCancel;

use index_types::with_cancel_mirror;

#[test]
fn cancellation_reaches_the_token_before_work_and_again_before_return() {
    for preset in [true, false] {
        let token = ExtractCancel::new();
        let flag = AtomicBool::new(preset);
        with_cancel_mirror(Some(&flag), &token, || {
            assert_eq!(token.is_set(), preset);
            flag.store(true, Ordering::Relaxed);
        });
        assert!(token.is_set());
    }
}

#[test]
fn automatic_window_allows_a_write_batch_and_four_items_per_worker() {
    use index_types::{pool_shape, IndexOptions};
    let mut options = IndexOptions { threads: 3, files_per_batch: 7, window: 0, ..Default::default() };
    assert_eq!(pool_shape(&options), (3, 19));
    options.window = 2;
    assert_eq!(pool_shape(&options), (3, 2));
}
