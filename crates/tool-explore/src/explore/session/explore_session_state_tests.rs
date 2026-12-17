// codechi:test zit
use super::*;

pub(super) fn emission(root: &str) -> ExploreEmission {
    ExploreEmission {
        project_root: root.into(),
        query: "q".into(),
        files: vec![ExploreFileEmission {
            path: "a.rs".into(),
            ranges: vec![ExploreLineRange { start: 1, end: 10 }],
            bytes: 100,
            fingerprint: Some("fp".into()),
            ranges_truncated: false,
        }],
        source_bytes: 100,
        response_bytes: 400,
    }
}

#[test]
fn independent_states_never_share_history_and_root_spellings_agree() {
    let mut a = ExploreSessionState::default();
    let b = ExploreSessionState::default();
    assert_eq!(a.record(emission("/repo/a")).unwrap().index, 1);
    assert_eq!(a.record(emission("/repo/a/./")).unwrap().index, 2);
    assert_eq!(a.call_count("/repo/a"), 2);
    assert_eq!(b.call_count("/repo/a"), 0);
    assert_eq!(a.snapshot().len(), 1);
    assert_eq!(a.for_project("/repo/a").unwrap().response_bytes, 800);
}

#[test]
fn counters_survive_eviction_and_views_are_bounded_deep_copies() {
    let mut s = ExploreSessionState::default();
    for _ in 0..13 {
        s.record(emission("/repo/a"));
    }
    let p = s.for_project("/repo/a").unwrap();
    assert_eq!(p.call_count, 13);
    assert_eq!(p.response_bytes, 5200);
    assert_eq!(p.calls.len(), 8);
    assert_eq!(p.calls[0].index, 6);
    let mut v = s.view();
    assert_eq!(v.projects[0].calls.len(), 4);
    v.projects[0].calls[0].emission.files[0].ranges.clear();
    assert_eq!(
        s.view().projects[0].calls[0].emission.files[0].ranges.len(),
        1
    );
    assert!(view_for_project(None, "/repo/a").is_none());
    assert_eq!(
        view_for_project(Some(&s.view()), "/new")
            .unwrap()
            .call_count,
        0
    );
}

#[test]
fn least_recently_used_projects_are_evicted_only_by_recording() {
    let mut s = ExploreSessionState::default();
    for root in ["/a", "/b", "/c", "/d", "/a", "/e"] {
        s.record(emission(root));
    }
    assert_eq!(s.snapshot().len(), 4);
    assert_eq!(s.call_count("/a"), 2);
    assert!(s.for_project("/b").is_none());
    assert!(s.record(emission("")).is_none());
    s.clear();
    assert!(s.snapshot().is_empty());
}

#[test]
fn caps_drop_detail_never_add_unemitted_ranges() {
    let mut e = emission("/a");
    e.files = (0..30)
        .map(|i| ExploreFileEmission {
            path: format!("{i}.rs"),
            bytes: i,
            fingerprint: None,
            ranges_truncated: false,
            ranges: (0..30)
                .map(|j| ExploreLineRange {
                    start: j * 100 + 1,
                    end: j * 100 + j + 2,
                })
                .collect(),
        })
        .collect();
    let mut s = ExploreSessionState::default();
    let c = s.record(e).unwrap();
    assert_eq!(c.emission.files.len(), 24);
    assert_eq!(c.emission.files[0].path, "29.rs");
    for f in c.emission.files {
        assert_eq!(f.ranges.len(), 24);
        assert!(f.ranges_truncated);
        assert_eq!(f.ranges[0].start, 601);
        assert_eq!(f.ranges.last().unwrap().start, 2901);
    }
}
