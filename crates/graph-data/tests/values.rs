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
    let error = GraphError::StaleLayer { layer: "overlay.db".into(), pinned: Some(3), base: 4 };
    let message = error.to_string();
    assert!(["overlay.db", "3", "4"].iter().all(|s| message.contains(s)));
}
