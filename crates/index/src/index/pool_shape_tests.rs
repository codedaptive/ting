// codechi:test zit
use super::pool_shape::pool_shape;
use super::IndexOptions;

#[test]
fn pool_shape_keeps_an_explicit_window_and_defaults_to_four_per_thread_plus_one_batch() {
    let rows = [
        ("explicit window kept", 3, 5, 0, (3, 5)),
        ("window 0, files_per_batch 0", 3, 0, 0, (3, 13)),
        ("window 0, files_per_batch 200", 3, 0, 200, (3, 212)),
    ];
    for (label, threads, window, files_per_batch, expected) in rows {
        let options = IndexOptions { threads, window, files_per_batch, ..IndexOptions::default() };
        assert_eq!(pool_shape(&options), expected, "row: {label}");
    }

    let (threads, window) = pool_shape(&IndexOptions::default());
    assert!(threads >= 1, "row: machine threads, files_per_batch 0: threads {threads}");
    assert_eq!(window, threads * 4 + 1, "row: machine threads, files_per_batch 0");
}
