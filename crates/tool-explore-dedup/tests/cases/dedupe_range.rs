use tool_explore_dedup::*;
use tool_explore_session::*;

#[test]
fn only_proven_runs_of_at_least_eight_lines_are_removed() {
    let range = ExploreLineRange { start: 1, end: 30 };
    let served = [ExploreLineRange { start: 2, end: 8 }, ExploreLineRange { start: 12, end: 20 }];
    let d = dedupe_range(range, &served, 8);
    assert_eq!(d.covered, vec![served[1]]);
    assert_eq!(d.emit, vec![ExploreLineRange { start: 1, end: 11 }, ExploreLineRange { start: 21, end: 30 }]);
}

#[test]
fn edits_and_unknown_fingerprints_always_reserve_the_source() {
    let mut state = ExploreSessionState::default();
    state.record(ExploreEmission {
        project_root: "/a".into(),
        query: "x".into(),
        files: vec![ExploreFileEmission {
            path: "a.rs".into(),
            ranges: vec![ExploreLineRange { start: 1, end: 20 }],
            bytes: 20,
            fingerprint: Some(file_fingerprint("first")),
            ranges_truncated: false,
        }],
        source_bytes: 20,
        response_bytes: 40,
    });
    let prior = state.for_project("/a").unwrap();
    assert!(served_ranges_for_file(None, "a.rs", &file_fingerprint("first")).is_empty());
    assert!(served_ranges_for_file(Some(&prior), "a.rs", "").is_empty());
    assert_eq!(served_ranges_for_file(Some(&prior), "a.rs", &file_fingerprint("first")).len(), 1);
    assert!(served_ranges_for_file(Some(&prior), "a.rs", &file_fingerprint("edited")).is_empty());
    assert!(served_ranges_for_file(Some(&prior), "other.rs", &file_fingerprint("first")).is_empty());
    let mut unknown = prior.clone();
    unknown.calls[0].emission.files[0].fingerprint = None;
    assert!(served_ranges_for_file(Some(&unknown), "a.rs", &file_fingerprint("first")).is_empty());
}
