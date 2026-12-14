use graph_data::GraphError;

#[test]
fn diagnostics_retain_context() {
    for error in [
        GraphError::Busy("why".into()),
        GraphError::Unreadable("why".into()),
        GraphError::InvalidRow("why".into()),
        GraphError::Backend("why".into()),
    ] {
        assert_eq!(error.to_string(), "why");
    }
}

#[test]
fn index_diagnostics_are_exact() {
    assert_eq!(GraphError::ReadOnly.to_string(), "the index was opened for reading; writes need the builder");
    assert_eq!(GraphError::ReservedPin.to_string(),
        "the overlay's base pin is set by `create`, `write_batch_pinned` or `write_batch_with_metadata`; `set_metadata` does not write it");
    let stale = |pinned| GraphError::StaleLayer {
        layer: graph_data::LayerId::new("overlay.db"), pinned, base: 4,
    }.to_string();
    assert_eq!(stale(Some(3)),
        "the overlay at overlay.db is pinned to base content revision 3, but its base is at 4; rebuild the overlay");
    assert_eq!(stale(None),
        "the overlay at overlay.db is not pinned to a base content revision (its base is at 4); rebuild the overlay");
}

#[test]
fn identity_keeps_the_supplied_path() {
    for path in ["", "dir/../index.db", "/base/layer.db"] {
        let id = graph_data::LayerId::new(path);
        assert_eq!(id.path().as_os_str(), std::ffi::OsStr::new(path));
    }
}

#[test]
fn completion_folds_the_whole_stack() {
    use graph_data::{status::stack_completion, IndexCompletion::*};
    assert_eq!(stack_completion([]), Unrecorded);
    assert_eq!(stack_completion([Complete, Complete]), Complete);
    assert_eq!(stack_completion([Unrecorded, Complete]), Unrecorded);
    assert_eq!(stack_completion([Complete, Unrecorded, Incomplete]), Incomplete);
    assert_eq!(stack_completion([Incomplete, Unrecorded]), Incomplete);
}

#[test]
fn index_values() {
    use graph_data::status::*;
    assert_eq!(graph_data::DEFAULT_INDEX_DIR, ".ccting");
    assert_eq!(graph_data::STATE_READ_TRIES, 3);
    assert_eq!(NOT_INDEXED_IGNORED_DATA_KEY, "not_indexed_ignored_data");
    assert_eq!(NOT_INDEXED_IGNORED_PATHS_KEY, "not_indexed_ignored_paths");
    assert_eq!(NOT_INDEXED_PASSED_OVER_DATA_KEY, "not_indexed_passed_over_data");
    assert_eq!(NOT_INDEXED_PASSED_OVER_KEY, "not_indexed_passed_over");
}
