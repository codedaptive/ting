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
    assert!(GraphError::ReadOnly.to_string().contains("reading"));
    assert!(GraphError::ReservedPin.to_string().contains("pin"));
    let error = GraphError::StaleLayer { layer: graph_data::LayerId::new("overlay.db"), pinned: Some(3), base: 4 };
    let message = error.to_string();
    assert!(["overlay.db", "3", "4"].iter().all(|s| message.contains(s)));
}

#[test]
fn identity_keeps_the_supplied_path() {
    for path in ["", "dir/../index.db", "/base/layer.db"] {
        let id = graph_data::LayerId::new(path);
        assert_eq!(id.path().as_os_str(), std::ffi::OsStr::new(path));
    }
}
