// codechi:test zit
use super::{explore_test_fixture::section, explore_trimmed_files::explore_trimmed_files};
use crate::explore::source::ExploreWantedSpan;
#[test]
fn the_measured_missing_body_survives_a_false_renderer_flag() {
    let mut s = section();
    s.wanted.push(ExploreWantedSpan {
        name: "alphaFlow".into(),
        kind: "function".into(),
        start: 1,
        end: 10,
        importance: 10.0,
        spine: false,
        qualified_name: None,
    });
    assert!(!s.clipped);
    assert_eq!(explore_trimmed_files(&[s]).len(), 1);
}
