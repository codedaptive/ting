use graph_data::{GraphError, LayerId};
use watch_sync_errors::{classify_store_error, WatchSyncError};

#[test]
fn only_busy_is_retried() {
    let text = "database table is locked";
    for diagnostic in ["", text, "writer occupied"] {
        let error = GraphError::Busy(diagnostic.into());
        assert_eq!(classify_store_error(&error), WatchSyncError::LockUnavailable(diagnostic.into()));
    }
    for error in [
        GraphError::Backend(text.into()),
        GraphError::Unreadable(text.into()),
        GraphError::InvalidRow(text.into()),
        GraphError::ReadOnly,
        GraphError::ReservedPin,
        GraphError::StaleLayer { layer: LayerId::new("layer"), pinned: None, base: 1 },
    ] {
        assert_eq!(classify_store_error(&error), WatchSyncError::Failed(error.to_string()));
    }
}

#[test]
fn all_modes_keep_their_diagnostic() {
    for error in [WatchSyncError::LockUnavailable("x".into()), WatchSyncError::Failed("x".into()),
                  WatchSyncError::NotHeld("x".into())] {
        assert_eq!(error.message(), "x");
    }
}
