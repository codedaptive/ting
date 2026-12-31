// codechi:test zit
use super::{prove_emitted_ranges, SourcePart, SourceView};
use crate::explore::session::ExploreLineRange;

const TEXT: &str = "fn alpha() {\n    body();\n}\n";

fn part(start: u32, end: u32, text: &str) -> SourcePart {
    SourcePart {
        range: ExploreLineRange { start, end },
        text: text.into(),
    }
}

#[test]
fn a_verbatim_numbered_part_proves_its_exact_disk_span() {
    let view = SourceView::new(TEXT, true);
    let parts = [part(1, 2, "1\tfn alpha() {\n2\t    body();")];
    assert_eq!(
        prove_emitted_ranges(&view, &parts),
        [ExploreLineRange { start: 1, end: 2 }]
    );
}

#[test]
fn an_unnumbered_verbatim_part_proves_its_disk_span() {
    let view = SourceView::new(TEXT, false);
    let parts = [part(1, 2, "fn alpha() {\n    body();")];
    assert_eq!(
        prove_emitted_ranges(&view, &parts),
        [ExploreLineRange { start: 1, end: 2 }]
    );
}

#[test]
fn a_trimmed_signature_proves_nothing() {
    let view = SourceView::new(TEXT, true);
    let parts = [part(2, 2, "2\tbody();")];
    assert!(prove_emitted_ranges(&view, &parts).is_empty());
}

#[test]
fn a_continuation_note_after_verbatim_text_still_proves_only_the_source_lines() {
    let view = SourceView::new(TEXT, false);
    let parts = [part(1, 1, "fn alpha() {\n\n... (gap) ...")];
    assert_eq!(
        prove_emitted_ranges(&view, &parts),
        [ExploreLineRange { start: 1, end: 1 }]
    );
}

#[test]
fn a_span_past_the_end_proves_only_the_real_lines() {
    let view = SourceView::new(TEXT, true);
    let parts = [part(3, 9, "3\t}\n4\t")];
    assert_eq!(
        prove_emitted_ranges(&view, &parts),
        [ExploreLineRange { start: 3, end: 4 }]
    );
}

#[test]
fn a_span_outside_the_file_proves_nothing() {
    let view = SourceView::new(TEXT, true);
    let parts = [part(9, 9, "9\t")];
    assert!(prove_emitted_ranges(&view, &parts).is_empty());
}

#[test]
fn a_mixed_list_proves_only_its_verbatim_parts_in_order() {
    let view = SourceView::new(TEXT, true);
    let parts = [
        part(1, 1, "1\tfn alpha() {"),
        part(2, 2, "2\tbody();"),
        part(3, 3, "3\t}"),
    ];
    assert_eq!(
        prove_emitted_ranges(&view, &parts),
        [
            ExploreLineRange { start: 1, end: 1 },
            ExploreLineRange { start: 3, end: 3 }
        ]
    );
}
