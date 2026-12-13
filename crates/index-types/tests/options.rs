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
    let mut options = IndexOptions {
        threads: 3,
        files_per_batch: 7,
        window: 0,
        ..Default::default()
    };
    assert_eq!(pool_shape(&options), (3, 19));
    options.window = 2;
    assert_eq!(pool_shape(&options), (3, 2));
}

#[test]
fn explicit_scan_survives_option_cloning() {
    use index_types::IndexOptions;
    use source_data::ScanConfig;
    let mut options = IndexOptions::default();
    assert!(options.scan.is_none());
    let scan = ScanConfig {
        overrides: [(".extra".into(), shared_model::Language::Rust)].into(),
        ..Default::default()
    };
    options.scan = Some(scan.clone());
    assert_eq!(options.clone().scan, Some(scan));
}

#[test]
fn no_flag_runs_once_and_preserves_the_token() {
    for set in [false, true] {
        let token = ExtractCancel::new();
        if set {
            token.set();
        }
        let mut calls = 0;
        assert_eq!(
            with_cancel_mirror(None, &token, || {
                calls += 1;
                42
            }),
            42
        );
        assert_eq!(calls, 1);
        assert_eq!(token.is_set(), set);
    }
}

#[test]
fn automatic_pool_and_minimum_batch() {
    let options = index_types::IndexOptions::default();
    let (threads, window) = index_types::pool_shape(&options);
    let available = std::thread::available_parallelism().map_or(1, |n| n.get());
    assert_eq!(threads, available.saturating_sub(1).max(1));
    assert_eq!(window, threads * 4 + 1);
}

#[test]
fn times_and_initial_counts() {
    use index_types::{elapsed_ms, new_index_result, now_ms, ResolutionOutcome};
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    let clock = || {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64
    };
    let before = clock();
    let stamp = now_ms();
    assert!((before..=clock()).contains(&stamp));
    assert_eq!(elapsed_ms(Duration::ZERO), 0.0);
    assert_eq!(elapsed_ms(Duration::from_micros(1250)), 1.25);
    for (count, scan) in [(0, 0.0), (3, 1.25), (usize::MAX, 0.5)] {
        let r = new_index_result(count, scan);
        assert_eq!((r.files_discovered, r.timings.scan_ms), (count, scan));
        assert!(!r.success && !r.cancelled && r.errors.is_empty() && r.warnings.is_empty());
        assert_eq!(
            [
                r.nodes_created,
                r.references_stored,
                r.edges_created,
                r.files_indexed,
                r.files_skipped,
                r.files_unsupported,
                r.files_errored
            ],
            [0; 7]
        );
        assert!(r.files_skipped_unsupported.is_none() && r.top_unsupported_extensions.is_none());
        assert!(matches!(r.resolution, ResolutionOutcome::NotRun { .. }));
    }
}
