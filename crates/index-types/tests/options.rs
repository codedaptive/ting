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

#[test]
fn explicit_scan_survives_option_cloning() {
    use index_types::{pool_shape, IndexOptions};
    use source_data::ScanConfig;
    let mut options = IndexOptions::default();
    assert!(options.scan.is_none());
    let (threads, window) = pool_shape(&options);
    assert!(threads >= 1);
    assert_eq!(window, 4 * threads + 1);
    let scan = ScanConfig {
        overrides: [(".extra".into(), shared_model::Language::Rust)].into(),
        ..Default::default()
    };
    options.scan = Some(scan.clone());
    assert_eq!(options.clone().scan, Some(scan));
    let token = ExtractCancel::new();
    assert_eq!(with_cancel_mirror(None, &token, || 7), 7);
    assert!(!token.is_set());
}

#[test]
fn progress_and_initial_result() {
    use index_types::{elapsed_ms, new_index_result, now_ms, IndexPhase::*, ResolutionOutcome};
    use std::time::Duration;
    for (phase, name, label) in [
        (Scanning, "scanning", Some("Scanning files...")),
        (Parsing, "parsing", Some("Parsing code...")),
        (Storing, "storing", None),
        (Resolving, "resolving", Some("Resolving refs...")),
        (Linking, "linking", Some("Linking dynamic dispatch...")),
    ] {
        assert_eq!(phase.progress_name(), name);
        assert_eq!(phase.label(), label);
    }
    assert_eq!(elapsed_ms(Duration::ZERO), 0.);
    assert_eq!(elapsed_ms(Duration::from_micros(500)), 0.5);
    assert!(now_ms() > 0);
    for count in [0, usize::MAX] {
        let result = new_index_result(count, 0.5);
        assert_eq!((result.files_discovered, result.timings.scan_ms), (count, 0.5));
        assert!(!result.success && !result.cancelled);
        assert_eq!((result.files_indexed, result.files_errored, result.edges_created), (0, 0, 0));
        assert!(result.errors.is_empty() && result.warnings.is_empty());
        assert!(matches!(result.resolution, ResolutionOutcome::NotRun { .. }));
    }
}
