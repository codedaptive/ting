// codechi:test zit
use super::*;
use crate::explore::session::ExploreLineRange;
use crate::explore::source::SourceView;
#[test]
fn suppressed_ranges_leave_only_disk_exact_narrowed_parts() {
    let text = (1..=30)
        .map(|n| format!("  line{n}\r"))
        .collect::<Vec<_>>()
        .join("\n");
    let view = SourceView::new(&text, true);
    let full = view.render(ExploreLineRange { start: 1, end: 30 }).unwrap();
    let covered = ExploreLineRange { start: 1, end: 10 };
    let out = dedupe_source_parts(&view, &[full], &[covered]);
    assert_eq!(out.covered, [covered]);
    assert_eq!(
        out.parts[0],
        view.render(ExploreLineRange { start: 11, end: 30 })
            .unwrap()
    );
}
