// codechi:test rit
use super::explore_render_fixture_tests::*;
use super::*;
use crate::explore::session::ExploreLineRange;
use crate::explore::source::SourcePart;
use crate::explore::source::SourceView;
#[test]
fn transformed_signatures_never_become_verbatim_history() {
    let raw = "  alpha();\r\n  beta();\r";
    let view = SourceView::new(raw, true);
    let parts = vec![
        SourcePart {
            range: ExploreLineRange { start: 1, end: 1 },
            text: "1\talpha();".into(),
        },
        view.render(ExploreLineRange { start: 2, end: 2 }).unwrap(),
    ];
    let b = BuiltSource {
        header: "file".into(),
        body: parts
            .iter()
            .map(|p| p.text.clone())
            .collect::<Vec<_>>()
            .join("\n"),
        parts,
        covered: vec![],
        wanted: vec![],
        clipped: true,
        mode: "skeleton".into(),
        full_body: String::new(),
        full_ranges: vec![],
        full_proof_ranges: vec![],
    };
    let out = finish_file_section(
        &group(vec![]),
        &FileSnapshot {
            text: raw.into(),
            fingerprint: "h".into(),
            stale: false,
        },
        &view,
        &SourceView::new(raw, false),
        b,
    );
    assert_eq!(out.ranges, [ExploreLineRange { start: 2, end: 2 }]);
    assert!(out.body.contains("2\t  beta();\r"));
    assert_eq!(out.delivered_ranges.len(), 2);
}
